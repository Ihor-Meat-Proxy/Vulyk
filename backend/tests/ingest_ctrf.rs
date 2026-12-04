//! #318: CTRF ingest format end-to-end.

use std::time::Duration;

use serde_json::Value;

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

async fn seed_run(client: &reqwest::Client, base: &str) -> (String, String) {
    let key = format!(
        "C{}",
        uuid::Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    );
    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&serde_json::json!({
            "key": key,
            "name": "CTRF Ingest",
            "ci_unmatched_policy": "off"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let project_id = project["id"].as_str().unwrap().to_string();

    let case: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/cases"))
        .json(&serde_json::json!({
            "key": format!("{key}-1"),
            "title": "Placeholder",
            "steps": [{ "action": "Do", "expected_result": "ok" }]
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let case_id = case["case"]["id"].as_str().unwrap().to_string();

    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&serde_json::json!({
            "name": "CTRF run",
            "case_ids": [case_id],
            "start": true
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    (project_id, run["run"]["id"].as_str().unwrap().to_string())
}

#[tokio::test]
async fn ctrf_fixture_ingests_attempts_flaky_and_statuses() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let (project_id, run_id) = seed_run(&client, &base).await;
    let pool = vulyk_api::db::connect(&std::env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();
    let run_uuid = uuid::Uuid::parse_str(&run_id).unwrap();

    let content = include_str!("fixtures/ingest/ctrf_mixed.json");
    let ingest: Value = client
        .post(format!("{base}/api/v1/runs/{run_id}/ingest"))
        .json(&serde_json::json!({
            "format": "ctrf",
            "content": content,
            "source": "ctrf"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(ingest["inserted"].as_i64().unwrap() >= 7, "ingest={ingest}");

    let flaky: (bool, i64, String) = sqlx::query_as(
        r#"SELECT tr.flaky_marker, COUNT(ra.id)::bigint, tr.status
           FROM test_results tr
           JOIN result_attempts ra ON ra.result_id = tr.id
           WHERE tr.run_id = $1 AND tr.external_id LIKE '%flaky login%'
           GROUP BY tr.id, tr.flaky_marker, tr.status"#,
    )
    .bind(run_uuid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(flaky.0, "flaky_marker stored");
    assert_eq!(flaky.1, 2, "retry + final attempt");
    assert_eq!(flaky.2, "Passed");

    let broken: (String,) = sqlx::query_as(
        "SELECT status FROM test_results WHERE run_id = $1 AND external_id LIKE '%broken setup%'",
    )
    .bind(run_uuid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(broken.0, "Broken");

    let other: (String,) = sqlx::query_as(
        "SELECT status FROM test_results WHERE run_id = $1 AND external_id LIKE '%unknown other%'",
    )
    .bind(run_uuid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(other.0, "Unknown");

    let shot: (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*)::bigint FROM attachments
           WHERE project_id = $1 AND filename = 'shot.png' AND kind = 'screenshot'"#,
    )
    .bind(uuid::Uuid::parse_str(&project_id).unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(shot.0, 1);

    // Alias format=ctrf_json + malformed → 400.
    let bad = client
        .post(format!("{base}/api/v1/runs/{run_id}/ingest"))
        .json(&serde_json::json!({
            "format": "ctrf_json",
            "content": "{\"results\":{}}",
            "source": "ctrf"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status(), 400);
}

#[tokio::test]
async fn ctrf_parameter_variants_keep_distinct_identity_keys() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let (_project_id, run_id) = seed_run(&client, &base).await;

    // No case_key → both insert under policy off.
    let content = r#"{
      "results": {
        "tool": { "name": "ctrf" },
        "tests": [
          {
            "name": "matrix",
            "status": "passed",
            "duration": 1,
            "parameters": { "browser": "chrome" }
          },
          {
            "name": "matrix",
            "status": "failed",
            "duration": 2,
            "message": "ff",
            "parameters": { "browser": "firefox" }
          }
        ]
      }
    }"#;
    let ingest: Value = client
        .post(format!("{base}/api/v1/runs/{run_id}/ingest"))
        .json(&serde_json::json!({
            "format": "ctrf",
            "content": content
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(ingest["inserted"], 2);

    let pool = vulyk_api::db::connect(&std::env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();
    let keys: Vec<(String,)> = sqlx::query_as(
        "SELECT identity_key FROM test_results WHERE run_id = $1 AND external_id = 'matrix' ORDER BY identity_key",
    )
    .bind(uuid::Uuid::parse_str(&run_id).unwrap())
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(keys.len(), 2);
    assert_ne!(keys[0].0, keys[1].0);
}
