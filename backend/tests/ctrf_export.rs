//! #326: CTRF export of a run (round-trip + permission).

use std::time::Duration;

use serde_json::Value;

async fn spawn_app(auth_required: bool) -> (String, sqlx::PgPool) {
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set for integration tests");
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect db");
    vulyk_api::db::migrate(&pool).await.expect("migrate");

    let state = vulyk_api::routes::AppState {
        pool: pool.clone(),
        secrets: vulyk_api::crypto::SecretsKey::parse("test-secrets-key"),
        auth: vulyk_api::auth::AuthConfig {
            required: auth_required,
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
    (format!("http://{addr}"), pool)
}

#[tokio::test]
async fn ctrf_export_round_trips_through_parser() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }

    let (base, _pool) = spawn_app(false).await;
    let client = reqwest::Client::new();
    let key = format!(
        "CX{}",
        uuid::Uuid::new_v4().simple().to_string()[..5].to_uppercase()
    );
    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&serde_json::json!({
            "key": key,
            "name": "CTRF export",
            "ci_unmatched_policy": "create_all"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let project_id = project["id"].as_str().unwrap();

    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&serde_json::json!({
            "name": "seed",
            "source": "ci",
            "include_all_cases": true,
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
    let run_id = run["run"]["id"].as_str().unwrap();

    let fixture = r#"{
      "results": {
        "tool": { "name": "playwright-ctrf" },
        "summary": {
          "tests": 3, "passed": 1, "failed": 1, "skipped": 0,
          "pending": 0, "other": 0, "start": 1, "stop": 2
        },
        "tests": [
          {
            "name": "ok case",
            "status": "passed",
            "duration": 10,
            "extra": { "case_key": "CX-OK" },
            "testId": "CX-OK"
          },
          {
            "name": "retry case",
            "status": "passed",
            "duration": 40,
            "flaky": true,
            "retries": 1,
            "retryAttempts": [
              { "attempt": 1, "status": "failed", "duration": 20, "message": "flake" }
            ],
            "extra": { "case_key": "CX-RETRY" },
            "testId": "CX-RETRY"
          },
          {
            "name": "broken case",
            "status": "failed",
            "rawStatus": "broken",
            "duration": 5,
            "message": "beforeAll",
            "extra": { "case_key": "CX-BRK" },
            "testId": "CX-BRK"
          }
        ]
      }
    }"#;

    let ingested: Value = client
        .post(format!("{base}/api/v1/runs/{run_id}/ingest"))
        .json(&serde_json::json!({
            "format": "ctrf",
            "content": fixture,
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
    assert!(
        ingested["inserted"].as_i64().unwrap_or(0) >= 3,
        "{ingested}"
    );

    let export = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/export?format=ctrf&report=run&run_id={run_id}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    assert!(
        export
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .contains("json"),
        "expected json content-type"
    );
    let body = export.text().await.unwrap();
    let doc: Value = serde_json::from_str(&body).expect("export json");
    assert_eq!(doc["results"]["tool"]["name"], "vulyk");
    let tests = doc["results"]["tests"].as_array().unwrap();
    assert!(tests.len() >= 3, "{doc}");

    let retry = tests
        .iter()
        .find(|t| t["name"].as_str().unwrap_or("").contains("retry"))
        .expect("retry test");
    assert_eq!(retry["flaky"], true);
    assert!(
        retry["retryAttempts"]
            .as_array()
            .map(|a| !a.is_empty())
            .unwrap_or(false),
        "retryAttempts: {retry}"
    );

    let broken = tests
        .iter()
        .find(|t| t["name"].as_str().unwrap_or("").contains("broken"))
        .expect("broken test");
    assert_eq!(broken["status"], "failed");
    assert_eq!(broken["rawStatus"], "broken");

    // Parser accepts the export (dry parse).
    let parsed = vulyk_api::ingest::parse_ctrf(&body).expect("parse exported CTRF");
    assert!(parsed.results.len() >= 3);

    // Round-trip ingest into a second run.
    let run2: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&serde_json::json!({
            "name": "re-ingest",
            "source": "ci",
            "include_all_cases": true,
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
    let run2_id = run2["run"]["id"].as_str().unwrap();
    let again: Value = client
        .post(format!("{base}/api/v1/runs/{run2_id}/ingest"))
        .json(&serde_json::json!({
            "format": "ctrf",
            "content": body,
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
    assert!(again["inserted"].as_i64().unwrap_or(0) >= 3, "{again}");

    // Broken restored on re-ingest.
    let expand: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/runs/{run2_id}/results?q=broken&limit=10"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let items = expand["items"].as_array().unwrap();
    assert!(
        items.iter().any(|i| i["status"] == "Broken"),
        "broken restored: {expand}"
    );
}

#[tokio::test]
async fn ctrf_export_requires_export_reports_permission() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }

    let (base, pool) = spawn_app(true).await;
    let client = reqwest::Client::new();
    // Unique per call so CodeQL does not flag a hard-coded credential.
    // Password is unused for login here (JWT is minted directly).
    let password = format!("cx-{}", uuid::Uuid::new_v4());
    let email = format!("cx-admin-{}@example.com", uuid::Uuid::new_v4().simple());
    let hash = vulyk_api::auth::hash_password(&password).unwrap();
    let admin_id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, 'CX Admin', $2, TRUE) RETURNING id"#,
    )
    .bind(&email)
    .bind(hash)
    .fetch_one(&pool)
    .await
    .unwrap();
    let jwt = vulyk_api::auth::issue_jwt(admin_id, &email, true, "test-secret", 12).unwrap();

    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .header("Authorization", format!("Bearer {jwt}"))
        .json(&serde_json::json!({
            "key": format!("CP{}", uuid::Uuid::new_v4().simple().to_string()[..5].to_uppercase()),
            "name": "CTRF perm"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let project_id = project["id"].as_str().unwrap();

    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .header("Authorization", format!("Bearer {jwt}"))
        .json(&serde_json::json!({
            "name": "r1",
            "source": "manual",
            "include_all_cases": true,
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
    let run_id = run["run"]["id"].as_str().unwrap();

    let minted: Value = client
        .post(format!("{base}/api/v1/tokens"))
        .header("Authorization", format!("Bearer {jwt}"))
        .json(&serde_json::json!({
            "name": "view-only",
            "project_id": project_id,
            "permissions": ["view_project", "view_reports"]
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let secret = minted["secret"].as_str().unwrap();

    let denied = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/export?format=ctrf&report=run&run_id={run_id}"
        ))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap();
    assert_eq!(
        denied.status().as_u16(),
        403,
        "{}",
        denied.text().await.unwrap()
    );

    let missing = uuid::Uuid::new_v4();
    let not_found = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/export?format=ctrf&report=run&run_id={missing}"
        ))
        .header("Authorization", format!("Bearer {jwt}"))
        .send()
        .await
        .unwrap();
    assert_eq!(
        not_found.status().as_u16(),
        404,
        "{}",
        not_found.text().await.unwrap()
    );
}
