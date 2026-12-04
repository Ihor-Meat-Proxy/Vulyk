//! #424: auto-create ingest must batch draft creates into few transactions so a
//! large unmatched upload finishes inside the job lock / reclaim window.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use serde_json::json;
use tokio::sync::Mutex;
use uuid::Uuid;

use vulyk_api::models::{BulkResultItem, CiUnmatchedPolicy};
use vulyk_api::services::ingest::{self, AUTO_CREATE_TX_OPENS};

/// Serialize tests that assert on the process-wide `AUTO_CREATE_TX_OPENS` counter.
static TX_COUNTER_LOCK: Mutex<()> = Mutex::const_new(());

async fn connect_pool() -> sqlx::PgPool {
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set for integration tests");
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect db");
    vulyk_api::db::migrate(&pool).await.expect("migrate");
    pool
}

async fn seed_project_run(pool: &sqlx::PgPool, n_hint: &str) -> (Uuid, Uuid) {
    let key = format!(
        "B{}",
        Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    );
    let project_id: Uuid = sqlx::query_scalar(
        r#"INSERT INTO projects (key, name, case_key_prefix, next_case_number, ci_unmatched_policy)
           VALUES ($1, $2, $3, 1, $4)
           RETURNING id"#,
    )
    .bind(&key)
    .bind(format!("Auto-create batch {n_hint}"))
    .bind(&key)
    .bind(CiUnmatchedPolicy::CreateAll.as_str())
    .fetch_one(pool)
    .await
    .expect("insert project");

    let seq: i32 = sqlx::query_scalar(
        r#"UPDATE projects SET next_run_number = next_run_number + 1
           WHERE id = $1 RETURNING next_run_number"#,
    )
    .bind(project_id)
    .fetch_one(pool)
    .await
    .expect("run seq");
    let prefix: String = sqlx::query_scalar("SELECT case_key_prefix FROM projects WHERE id = $1")
        .bind(project_id)
        .fetch_one(pool)
        .await
        .expect("prefix");
    let display_id = format!("{prefix}-R-{seq}");
    let slug = format!("{prefix}-R-ci-{seq}-20260101T000000Z");

    let run_id: Uuid = sqlx::query_scalar(
        r#"INSERT INTO test_runs (
             project_id, name, source, status, lifecycle,
             display_id, slug, seq_number
           ) VALUES ($1, 'batch-run', 'ci', 'open', 'ci', $2, $3, $4)
           RETURNING id"#,
    )
    .bind(project_id)
    .bind(&display_id)
    .bind(&slug)
    .bind(seq)
    .fetch_one(pool)
    .await
    .expect("insert run");

    (project_id, run_id)
}

fn unmatched_items(count: usize, prefix: &str) -> Vec<BulkResultItem> {
    (0..count)
        .map(|i| {
            let aid = format!("{prefix}::case-{i:04}");
            BulkResultItem {
                case_id: None,
                case_key: None,
                automation_id: Some(aid.clone()),
                title: Some(format!("auto {i}")),
                status: "passed".into(),
                message: String::new(),
                external_id: Some(aid),
                duration_ms: None,
                raw: None,
                executed_at: None,
                attempts: vec![],
                attachments: vec![],
                flaky_marker: false,
                parameters: serde_json::json!([]),
                labels: serde_json::json!({}),
                identity_key: None,
            }
        })
        .collect()
}

/// Regression: N distinct auto-creates must open O(1) transactions (one per
/// SYNC_BATCH chunk), not one transaction per row. Fails on the pre-fix path.
#[tokio::test]
async fn large_auto_create_uses_one_tx_per_chunk_not_per_row() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let _guard = TX_COUNTER_LOCK.lock().await;
    let pool = connect_pool().await;
    let (project_id, run_id) = seed_project_run(&pool, "tx-count").await;

    let n = 80usize;
    let items = unmatched_items(n, "batch.tx");

    AUTO_CREATE_TX_OPENS.store(0, Ordering::SeqCst);
    let report = ingest::persist_results(&pool, run_id, project_id, &items, "ci", false, false)
        .await
        .expect("persist");

    assert_eq!(report.inserted as usize, n);
    assert_eq!(report.auto_created_cases.len(), n);
    assert!(
        report.unmatched_case_keys.is_empty(),
        "all rows should auto-create: {:?}",
        report.unmatched_case_keys
    );

    let tx_opens = AUTO_CREATE_TX_OPENS.load(Ordering::SeqCst);
    // 80 rows fit in one SYNC_BATCH (500) → exactly one auto-create transaction.
    assert_eq!(
        tx_opens, 1,
        "expected one auto-create transaction for {n} drafts, got {tx_opens} (per-row path regresses)"
    );

    let case_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM test_cases WHERE project_id = $1 AND status = 'draft'",
    )
    .bind(project_id)
    .fetch_one(&pool)
    .await
    .expect("count cases");
    assert_eq!(case_count as usize, n);

    // Keys must be unique and allocated.
    let keys: Vec<String> =
        sqlx::query_scalar("SELECT key FROM test_cases WHERE project_id = $1 ORDER BY key")
            .bind(project_id)
            .fetch_all(&pool)
            .await
            .expect("keys");
    let mut uniq = keys.clone();
    uniq.sort();
    uniq.dedup();
    assert_eq!(uniq.len(), n, "allocated case keys must be unique");
}

/// Concurrency/stress: large auto-create work under a short reclaim TTL finishes
/// while the owner heartbeats — second worker must not steal the lock (#424).
#[tokio::test]
async fn large_auto_create_batch_finishes_inside_lock_window() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let _guard = TX_COUNTER_LOCK.lock().await;
    let pool = connect_pool().await;
    let (project_id, run_id) = seed_project_run(&pool, "lock-window").await;

    let worker_a = format!("ac-a-{}", Uuid::new_v4());
    let worker_b = format!("ac-b-{}", Uuid::new_v4());
    let job = vulyk_api::services::jobs::enqueue(
        &pool,
        "ingest",
        json!({"probe": "auto-create-batch", "run_id": run_id}),
        5,
    )
    .await
    .expect("enqueue");

    sqlx::query(
        r#"UPDATE jobs
           SET status = 'running',
               attempts = 1,
               locked_at = NOW(),
               locked_by = $2,
               updated_at = NOW()
           WHERE id = $1"#,
    )
    .bind(job.id)
    .bind(&worker_a)
    .execute(&pool)
    .await
    .expect("claim as A");

    let hb_pool = pool.clone();
    let hb_id = job.id;
    let hb_worker = worker_a.clone();
    let heartbeat = tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_millis(300));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        ticker.tick().await;
        loop {
            ticker.tick().await;
            if !vulyk_api::services::jobs::heartbeat(&hb_pool, hb_id, &hb_worker)
                .await
                .unwrap_or(false)
            {
                break;
            }
        }
    });

    let n = 200usize;
    let items = unmatched_items(n, "batch.lock");
    AUTO_CREATE_TX_OPENS.store(0, Ordering::SeqCst);
    let started = Instant::now();

    // Background reclaim sweeps with a 2s stale window while work runs.
    let reclaim_pool = pool.clone();
    let reclaim = tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_millis(500));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            ticker.tick().await;
            let _ = vulyk_api::services::jobs::reclaim_stale(&reclaim_pool, 2).await;
        }
    });

    let report = ingest::persist_results(&pool, run_id, project_id, &items, "ci", false, false)
        .await
        .expect("persist large auto-create");
    let elapsed = started.elapsed();

    reclaim.abort();
    heartbeat.abort();

    assert_eq!(report.inserted as usize, n);
    assert_eq!(report.auto_created_cases.len(), n);
    let tx_opens = AUTO_CREATE_TX_OPENS.load(Ordering::SeqCst);
    assert_eq!(tx_opens, 1, "batched path must use one TX for {n} drafts");

    // Must finish well inside a short reclaim window (production is 15m; we use 2s).
    assert!(
        elapsed < Duration::from_secs(10),
        "large auto-create took {elapsed:?}; expected <10s so it stays inside lock window"
    );

    // Worker B must not have been able to steal during the work.
    let stolen: Option<Uuid> = sqlx::query_scalar(
        r#"
        UPDATE jobs
        SET status = 'running',
            attempts = attempts + 1,
            locked_at = NOW(),
            locked_by = $2,
            updated_at = NOW()
        WHERE id = $1
          AND status = 'pending'
        RETURNING id
        "#,
    )
    .bind(job.id)
    .bind(&worker_b)
    .fetch_optional(&pool)
    .await
    .expect("steal attempt");
    assert!(
        stolen.is_none(),
        "second worker must not reclaim during batched auto-create"
    );

    let mid = vulyk_api::services::jobs::get_job(&pool, job.id)
        .await
        .expect("get")
        .expect("exists");
    assert_eq!(mid.status, "running");
    assert_eq!(mid.locked_by.as_deref(), Some(worker_a.as_str()));
    assert_eq!(mid.attempts, 1);

    vulyk_api::services::jobs::complete(
        &pool,
        job.id,
        json!({"inserted": n, "elapsed_ms": elapsed.as_millis()}),
    )
    .await
    .expect("complete");

    let _ = sqlx::query("DELETE FROM jobs WHERE id = $1")
        .bind(job.id)
        .execute(&pool)
        .await;

    eprintln!(
        "auto-create batch n={n} elapsed={elapsed:?} tx_opens={tx_opens} (lock window stress)"
    );
}
