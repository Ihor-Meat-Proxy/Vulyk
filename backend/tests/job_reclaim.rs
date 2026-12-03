//! Stale `running` jobs must be reclaimed so ingest does not stall after crashes.
//! Live locks must heartbeat so long work is not applied twice (#419).

use std::time::Duration;

use serde_json::json;
use uuid::Uuid;

#[tokio::test]
async fn reclaim_stale_running_job_then_claim() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    };

    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect db");
    vulyk_api::db::migrate(&pool).await.expect("migrate");

    let job = vulyk_api::services::jobs::enqueue(&pool, "ingest", json!({}), 5)
        .await
        .expect("enqueue");

    // Simulate a worker that claimed the job and then died.
    sqlx::query(
        r#"UPDATE jobs
           SET status = 'running',
               attempts = 1,
               locked_at = NOW() - INTERVAL '20 minutes',
               locked_by = 'dead-worker',
               updated_at = NOW() - INTERVAL '20 minutes'
           WHERE id = $1"#,
    )
    .bind(job.id)
    .execute(&pool)
    .await
    .expect("mark stale");

    // Parallel cargo tests share DATABASE_URL; another claim_next may have
    // already reclaimed this row. Assert the planted job ends pending, not
    // that this particular call's rows_affected is non-zero.
    let _ = vulyk_api::services::jobs::reclaim_stale(&pool, 15 * 60)
        .await
        .expect("reclaim");

    let after = vulyk_api::services::jobs::get_job(&pool, job.id)
        .await
        .expect("get")
        .expect("job exists");
    assert_eq!(
        after.status, "pending",
        "stale running job must be requeued (got status={})",
        after.status
    );
    assert!(after.locked_at.is_none());
    assert!(after.locked_by.is_none());

    // claim_next runs reclaim first; with a fresh lock age of 0 it should not
    // re-pending our already-pending job. Bring it to the front and claim it.
    sqlx::query("UPDATE jobs SET run_at = NOW() - INTERVAL '365 days' WHERE id = $1")
        .bind(job.id)
        .execute(&pool)
        .await
        .expect("prioritize");

    let mut claimed_ours = false;
    for _ in 0..32 {
        let Some(claimed) = vulyk_api::services::jobs::claim_next(&pool, "test-worker")
            .await
            .expect("claim")
        else {
            break;
        };
        if claimed.id == job.id {
            claimed_ours = true;
            break;
        }
        // Finish unrelated jobs so a shared CI database cannot starve this assertion.
        vulyk_api::services::jobs::complete(&pool, claimed.id, json!({"ok": true}))
            .await
            .expect("complete unrelated");
    }
    assert!(
        claimed_ours,
        "reclaimed job must be claimable via claim_next"
    );

    let _ = sqlx::query("DELETE FROM jobs WHERE id = $1")
        .bind(job.id)
        .execute(&pool)
        .await;
}

#[tokio::test]
async fn reclaim_exhausted_attempts_marks_failed() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    };

    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect db");
    vulyk_api::db::migrate(&pool).await.expect("migrate");

    let job = vulyk_api::services::jobs::enqueue(&pool, "ingest", json!({}), 1)
        .await
        .expect("enqueue");

    sqlx::query(
        r#"UPDATE jobs
           SET status = 'running',
               attempts = 1,
               max_attempts = 1,
               locked_at = NOW() - INTERVAL '30 minutes',
               locked_by = 'dead-worker'
           WHERE id = $1"#,
    )
    .bind(job.id)
    .execute(&pool)
    .await
    .expect("mark stale exhausted");

    let _ = vulyk_api::services::jobs::reclaim_stale(&pool, 15 * 60)
        .await
        .expect("reclaim");

    let after = vulyk_api::services::jobs::get_job(&pool, job.id)
        .await
        .expect("get")
        .expect("job exists");
    assert_eq!(after.status, "failed");
    assert!(after.completed_at.is_some());

    let _ = sqlx::query("DELETE FROM jobs WHERE id = $1")
        .bind(job.id)
        .execute(&pool)
        .await;
}

/// Two workers + short reclaim TTL: a heartbeating owner keeps the lock past
/// the stale window so a second worker cannot reclaim and double-apply (#419).
///
/// Avoids `claim_next` / global env overrides so parallel cargo tests sharing
/// `DATABASE_URL` cannot steal or complete this row while draining the queue.
#[tokio::test]
async fn heartbeat_keeps_lock_under_short_reclaim_two_workers() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    };

    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect db");
    vulyk_api::db::migrate(&pool).await.expect("migrate");

    let worker_a = format!("hb-a-{}", Uuid::new_v4());
    let worker_b = format!("hb-b-{}", Uuid::new_v4());
    let job = vulyk_api::services::jobs::enqueue(
        &pool,
        "ingest",
        json!({"probe": true, "owner": worker_a}),
        5,
    )
    .await
    .expect("enqueue");

    // Simulate worker A claim without touching other pending jobs.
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
        let mut ticker = tokio::time::interval(Duration::from_millis(400));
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

    // Past several 2s stale windows while A heartbeats.
    tokio::time::sleep(Duration::from_secs(5)).await;

    let _ = vulyk_api::services::jobs::reclaim_stale(&pool, 2)
        .await
        .expect("reclaim sweep");

    // Worker B: only succeed if our row was wrongly returned to pending.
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
    .expect("worker B steal attempt");
    assert!(
        stolen.is_none(),
        "second worker must not claim a heartbeating job"
    );

    let mid = vulyk_api::services::jobs::get_job(&pool, job.id)
        .await
        .expect("get")
        .expect("exists");
    assert_eq!(
        mid.status, "running",
        "heartbeating job must still be running after stale window"
    );
    assert_eq!(mid.locked_by.as_deref(), Some(worker_a.as_str()));
    assert_eq!(mid.attempts, 1, "must not be re-claimed (attempts bumped)");

    heartbeat.abort();
    vulyk_api::services::jobs::complete(&pool, job.id, json!({"applied_once": true}))
        .await
        .expect("complete once");

    let done = vulyk_api::services::jobs::get_job(&pool, job.id)
        .await
        .expect("get")
        .expect("exists");
    assert_eq!(done.status, "completed");
    assert_eq!(done.attempts, 1);
    assert_eq!(
        done.result,
        Some(json!({"applied_once": true})),
        "result applied exactly once"
    );

    // Control: without heartbeat, a stale lock IS reclaimed (scoped to this id).
    let orphan = vulyk_api::services::jobs::enqueue(&pool, "ingest", json!({"orphan": true}), 5)
        .await
        .expect("enqueue orphan");
    sqlx::query(
        r#"UPDATE jobs
           SET status = 'running', attempts = 1,
               locked_at = NOW() - INTERVAL '10 seconds',
               locked_by = 'dead-worker'
           WHERE id = $1"#,
    )
    .bind(orphan.id)
    .execute(&pool)
    .await
    .expect("plant orphan");
    let _ = vulyk_api::services::jobs::reclaim_stale(&pool, 2)
        .await
        .expect("reclaim orphan sweep");
    let orphan_after = vulyk_api::services::jobs::get_job(&pool, orphan.id)
        .await
        .expect("get")
        .expect("exists");
    assert_eq!(
        orphan_after.status, "pending",
        "non-heartbeating stale lock must reclaim"
    );

    let _ = sqlx::query("DELETE FROM jobs WHERE id = ANY($1)")
        .bind(&[job.id, orphan.id][..])
        .execute(&pool)
        .await;
}
