//! #426: idle stale-run / job-reclaim sweeps must not hit the DB on every tick.

use std::sync::atomic::Ordering;
use std::time::Duration;

use uuid::Uuid;

use vulyk_api::jobs::{self, STALE_RUN_SWEEP_DB_HITS};
use vulyk_api::services::jobs::{self as jobs_svc, RECLAIM_DB_HITS};

async fn connect_pool() -> sqlx::PgPool {
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set for integration tests");
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect db");
    vulyk_api::db::migrate(&pool).await.expect("migrate");
    pool
}

/// Regression: many idle `claim_next` calls must not reclaim on every call.
/// Fails on the pre-fix path (reclaim once per claim when the queue is empty).
#[tokio::test]
async fn idle_claim_next_bounds_reclaim_db_hits() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let pool = connect_pool().await;
    let worker = format!("sweep-{}", Uuid::new_v4());

    // Drain leftover pending jobs from a shared CI database first.
    std::env::set_var("VULYK_JOB_RECLAIM_INTERVAL_SECS", "0");
    for _ in 0..64 {
        let Some(job) = jobs_svc::claim_next(&pool, &worker)
            .await
            .expect("drain claim")
        else {
            break;
        };
        let _ = jobs_svc::complete(&pool, job.id, serde_json::json!({"drained": true})).await;
    }

    // Idle path with a coarse reclaim interval.
    std::env::set_var("VULYK_JOB_RECLAIM_INTERVAL_SECS", "60");
    RECLAIM_DB_HITS.store(0, Ordering::SeqCst);
    let rounds = 25usize;
    for _ in 0..rounds {
        if let Some(job) = jobs_svc::claim_next(&pool, &worker)
            .await
            .expect("claim_next")
        {
            let _ = jobs_svc::complete(&pool, job.id, serde_json::json!({"ok": true})).await;
        }
    }
    let hits = RECLAIM_DB_HITS.load(Ordering::SeqCst);
    assert!(
        hits <= 2,
        "expected ≤2 reclaim DB hits across {rounds} idle claims, got {hits} (unthrottled regresses)"
    );
    eprintln!("idle claim_next rounds={rounds} reclaim_db_hits={hits}");
}

/// Regression: rapid maybe_expire / GET-path sweeps stay bounded while idle.
#[tokio::test]
async fn stale_run_sweep_interval_bounds_db_hits() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    std::env::set_var("VULYK_STALE_RUN_SWEEP_SECS", "60");

    let pool = connect_pool().await;
    STALE_RUN_SWEEP_DB_HITS.store(0, Ordering::SeqCst);

    let rounds = 20usize;
    for _ in 0..rounds {
        let _ = jobs::maybe_expire_stale_runs(&pool).await.expect("sweep");
    }
    let hits = STALE_RUN_SWEEP_DB_HITS.load(Ordering::SeqCst);
    // One due sweep runs queued + in_progress (=2 UPDATE statements).
    assert!(
        hits <= 4,
        "expected ≤4 expire DB hits across {rounds} maybe_expire calls, got {hits}"
    );
    eprintln!("maybe_expire rounds={rounds} stale_run_sweep_db_hits={hits}");
}

/// GET run must not force an unthrottled expire on every request.
#[tokio::test]
async fn get_run_does_not_sweep_every_request() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    std::env::set_var("VULYK_STALE_RUN_SWEEP_SECS", "60");

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect");
    vulyk_api::db::migrate(&pool).await.expect("migrate");

    let state = vulyk_api::routes::AppState {
        pool: pool.clone(),
        secrets: vulyk_api::crypto::SecretsKey::parse("test-secrets-key"),
        auth: vulyk_api::auth::AuthConfig {
            required: false,
            jwt_secret: "test-secret".into(),
            jwt_ttl_hours: 12,
            session_ttl_hours: 168,
        },
        login_throttle: vulyk_api::auth::LoginThrottle::new(),
        password_policy: vulyk_api::auth::PasswordPolicy::from_env(),
    };
    let app = vulyk_api::routes::app_router(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve");
    });
    tokio::time::sleep(Duration::from_millis(50)).await;
    let base = format!("http://{addr}");
    let client = reqwest::Client::new();

    let key = format!(
        "S{}",
        Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    );
    let project: serde_json::Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&serde_json::json!({ "key": key, "name": "Sweep throttle" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let project_id = project["id"].as_str().unwrap();
    let run: serde_json::Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&serde_json::json!({ "name": "sweep-run", "source": "manual" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let run_id = run
        .get("id")
        .or_else(|| run.get("run").and_then(|r| r.get("id")))
        .and_then(|v| v.as_str())
        .unwrap();

    STALE_RUN_SWEEP_DB_HITS.store(0, Ordering::SeqCst);
    let rounds = 15usize;
    for _ in 0..rounds {
        client
            .get(format!("{base}/api/v1/projects/{project_id}/runs/{run_id}"))
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap();
    }
    let hits = STALE_RUN_SWEEP_DB_HITS.load(Ordering::SeqCst);
    assert!(
        hits <= 4,
        "GET run must not expire on every request: {hits} hits across {rounds} GETs"
    );
    eprintln!("GET run rounds={rounds} stale_run_sweep_db_hits={hits}");
}
