//! #425: run detail must not embed an unbounded items payload.
//! Large runs (e.g. 10k items) return a capped preview; full lists use pagination.

use std::time::{Duration, Instant};

use serde_json::Value;
use uuid::Uuid;

use vulyk_api::models::PAGE_MAX_LIMIT;
use vulyk_api::services::runs::{load_run_items, load_run_items_page};

async fn spawn_app() -> String {
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set for integration tests");
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect db");
    vulyk_api::db::migrate(&pool).await.expect("migrate");

    let state = vulyk_api::routes::AppState {
        pool,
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
    format!("http://{addr}")
}

/// Seed a project + run with `n` run_items (unique cases) via bulk SQL.
async fn seed_large_run(pool: &sqlx::PgPool, n: i32) -> (Uuid, Uuid) {
    let key = format!(
        "C{}",
        Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    );
    let project_id: Uuid = sqlx::query_scalar(
        r#"INSERT INTO projects (key, name, case_key_prefix, next_case_number)
           VALUES ($1, $2, $3, $4)
           RETURNING id"#,
    )
    .bind(&key)
    .bind(format!("Cap test {n}"))
    .bind(&key)
    .bind(n + 1)
    .fetch_one(pool)
    .await
    .expect("project");

    let seq: i32 = sqlx::query_scalar(
        r#"UPDATE projects SET next_run_number = next_run_number + 1
           WHERE id = $1 RETURNING next_run_number"#,
    )
    .bind(project_id)
    .fetch_one(pool)
    .await
    .expect("run seq");
    let display_id = format!("{key}-R-{seq}");
    let slug = format!("{key}-R-ci-{seq}-20260101T000000Z");
    let run_id: Uuid = sqlx::query_scalar(
        r#"INSERT INTO test_runs (
             project_id, name, source, status, lifecycle,
             display_id, slug, seq_number
           ) VALUES ($1, 'large-run', 'ci', 'open', 'ci', $2, $3, $4)
           RETURNING id"#,
    )
    .bind(project_id)
    .bind(&display_id)
    .bind(&slug)
    .bind(seq)
    .fetch_one(pool)
    .await
    .expect("run");

    // Bulk-insert cases then run_items (unique case_id per item).
    sqlx::query(
        r#"INSERT INTO test_cases
             (project_id, suite_id, key, title, description, precondition, priority, status, sort_order)
           SELECT $1, NULL, $2 || '-' || g, 'case ' || g, '', '', 'medium', 'ready', g
           FROM generate_series(1, $3) AS g"#,
    )
    .bind(project_id)
    .bind(&key)
    .bind(n)
    .execute(pool)
    .await
    .expect("bulk cases");

    sqlx::query(
        r#"INSERT INTO run_items (run_id, case_id, status, sort_order)
           SELECT $1, tc.id, 'Untested', tc.sort_order
           FROM test_cases tc
           WHERE tc.project_id = $2
           ORDER BY tc.sort_order"#,
    )
    .bind(run_id)
    .bind(project_id)
    .execute(pool)
    .await
    .expect("bulk run_items");

    // Keep progress counters honest for detail assertions.
    sqlx::query(
        r#"UPDATE test_runs SET
             pass_count = 0, fail_count = 0, skip_count = 0, blocked_count = 0,
             updated_at = NOW()
           WHERE id = $1"#,
    )
    .bind(run_id)
    .execute(pool)
    .await
    .ok();

    (project_id, run_id)
}

/// Regression: embed path must return ≤ PAGE_MAX_LIMIT even when the run has
/// far more items. Fails when `load_run_items` still uses unbounded fetch_all.
#[tokio::test]
async fn run_detail_caps_embedded_items_for_large_run() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let pool = vulyk_api::db::connect(&std::env::var("DATABASE_URL").unwrap())
        .await
        .expect("connect");
    vulyk_api::db::migrate(&pool).await.expect("migrate");

    let n = 10_000i32;
    let started = Instant::now();
    let (project_id, run_id) = seed_large_run(&pool, n).await;
    eprintln!("seeded {n} run_items in {:?}", started.elapsed());

    let embed = load_run_items(&pool, run_id).await.expect("embed");
    assert!(
        embed.len() as i64 <= PAGE_MAX_LIMIT,
        "embedded items {} exceeds PAGE_MAX_LIMIT {PAGE_MAX_LIMIT}",
        embed.len()
    );
    assert_eq!(
        embed.len() as i64,
        PAGE_MAX_LIMIT,
        "expected a full first page of {PAGE_MAX_LIMIT}"
    );

    let (page, total) = load_run_items_page(&pool, run_id, PAGE_MAX_LIMIT, 0)
        .await
        .expect("page");
    assert_eq!(total, i64::from(n));
    assert_eq!(page.len() as i64, PAGE_MAX_LIMIT);

    // HTTP detail: payload must stay bounded (well under unbounded 10k embed).
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let t0 = Instant::now();
    let resp = client
        .get(format!("{base}/api/v1/projects/{project_id}/runs/{run_id}"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    let body = resp.bytes().await.unwrap();
    let elapsed = t0.elapsed();
    let detail: Value = serde_json::from_slice(&body).unwrap();
    let items = detail["items"].as_array().unwrap();
    assert_eq!(items.len() as i64, PAGE_MAX_LIMIT);
    assert_eq!(detail["progress"]["total"], n);

    // Unbounded 10k items would be multi-MB; capped preview should stay modest.
    assert!(
        body.len() < 2_000_000,
        "detail payload {} bytes still too large for capped embed",
        body.len()
    );
    eprintln!(
        "run detail n={n} embed={} payload_bytes={} elapsed={elapsed:?}",
        items.len(),
        body.len()
    );

    let page_json: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/runs/{run_id}/items?limit=500&offset=500"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(page_json["total"], n);
    assert_eq!(page_json["limit"], 500);
    assert_eq!(page_json["offset"], 500);
    assert_eq!(page_json["items"].as_array().unwrap().len(), 500);
}

/// History endpoints also respect PAGE_MAX_LIMIT (#425).
#[tokio::test]
async fn run_results_history_is_capped() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let pool = vulyk_api::db::connect(&std::env::var("DATABASE_URL").unwrap())
        .await
        .expect("connect");
    vulyk_api::db::migrate(&pool).await.expect("migrate");

    let n = 600i32;
    let (project_id, run_id) = seed_large_run(&pool, n).await;
    // One result row per run_item.
    sqlx::query(
        r#"INSERT INTO test_results (run_id, case_id, run_item_id, status, source, executed_at)
           SELECT ri.run_id, ri.case_id, ri.id, 'Passed', 'ci', NOW()
           FROM run_items ri
           WHERE ri.run_id = $1"#,
    )
    .bind(run_id)
    .execute(&pool)
    .await
    .expect("bulk results");

    let history = vulyk_api::services::results::list_run_results_history(&pool, run_id, None)
        .await
        .expect("history");
    assert!(
        history.len() as i64 <= PAGE_MAX_LIMIT,
        "history {} exceeds cap",
        history.len()
    );
    assert_eq!(history.len() as i64, PAGE_MAX_LIMIT);

    let _ = project_id;
}
