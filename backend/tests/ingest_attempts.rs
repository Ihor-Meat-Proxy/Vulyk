//! #317: ingest retries, steps, and attachments from Playwright / JUnit / Vulyk JSON.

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

async fn seed_ci_run(client: &reqwest::Client, base: &str) -> (String, String) {
    let key = format!(
        "I{}",
        uuid::Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    );
    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&serde_json::json!({
            "key": key,
            "name": "Ingest Attempts",
            "description": "#317"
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
            "title": "Retry case",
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
            "name": "CI ingest attempts",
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
    let run_id = run["run"]["id"].as_str().unwrap().to_string();
    (project_id, run_id)
}

#[tokio::test]
async fn playwright_retry_stores_attempts_and_steps() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let (_project_id, run_id) = seed_ci_run(&client, &base).await;
    let pool = vulyk_api::db::connect(&std::env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();
    let run_uuid = uuid::Uuid::parse_str(&run_id).unwrap();

    let content = include_str!("fixtures/ingest/playwright_retry.json");
    let ingest: Value = client
        .post(format!("{base}/api/v1/runs/{run_id}/ingest"))
        .json(&serde_json::json!({
            "format": "playwright_json",
            "content": content,
            "source": "playwright"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(ingest["inserted"].as_i64().unwrap() >= 3, "ingest={ingest}");

    let flaky: (uuid::Uuid, String, i64) = sqlx::query_as(
        r#"SELECT tr.id, tr.status, COUNT(ra.id)::bigint
           FROM test_results tr
           JOIN result_attempts ra ON ra.result_id = tr.id
           WHERE tr.run_id = $1
             AND tr.external_id LIKE '%flaky login retry%'
           GROUP BY tr.id, tr.status"#,
    )
    .bind(run_uuid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(flaky.1, "Passed");
    assert_eq!(flaky.2, 2);

    let step_count: (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*)::bigint FROM result_attempt_steps s
           JOIN result_attempts ra ON ra.id = s.attempt_id
           WHERE ra.result_id = $1"#,
    )
    .bind(flaky.0)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(step_count.0 >= 2, "nested steps persisted");

    let statuses: Vec<(i32, String)> = sqlx::query_as(
        "SELECT attempt_index, status FROM result_attempts WHERE result_id = $1 ORDER BY attempt_index",
    )
    .bind(flaky.0)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(statuses[0], (0, "Failed".into()));
    assert_eq!(statuses[1], (1, "Passed".into()));

    // Idempotent re-ingest: same external_id+status → no new rows / attempts.
    let again: Value = client
        .post(format!("{base}/api/v1/runs/{run_id}/ingest"))
        .json(&serde_json::json!({
            "format": "playwright_json",
            "content": content,
            "source": "playwright"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(again["inserted"], 0, "idempotent replay");

    let attempt_count: (i64,) =
        sqlx::query_as("SELECT COUNT(*)::bigint FROM result_attempts WHERE result_id = $1")
            .bind(flaky.0)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(attempt_count.0, 2, "no duplicate attempts after replay");
}

#[tokio::test]
async fn junit_rerun_and_system_out_attachment() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let (project_id, run_id) = seed_ci_run(&client, &base).await;

    let content = include_str!("fixtures/ingest/junit_rerun.xml");
    let ingest: Value = client
        .post(format!("{base}/api/v1/runs/{run_id}/ingest"))
        .json(&serde_json::json!({
            "format": "junit",
            "content": content,
            "source": "junit"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(ingest["inserted"].as_i64().unwrap() >= 3);

    let pool = vulyk_api::db::connect(&std::env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();
    let run_uuid = uuid::Uuid::parse_str(&run_id).unwrap();

    let flaky: (uuid::Uuid, String, i64) = sqlx::query_as(
        r#"SELECT tr.id, tr.status, COUNT(ra.id)::bigint
           FROM test_results tr
           JOIN result_attempts ra ON ra.result_id = tr.id
           WHERE tr.run_id = $1 AND tr.external_id = 'com.example.Login::flaky'
           GROUP BY tr.id, tr.status"#,
    )
    .bind(run_uuid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(flaky.1, "Failed");
    assert_eq!(flaky.2, 2);

    let broken: (String,) = sqlx::query_as(
        "SELECT status FROM test_results WHERE run_id = $1 AND external_id = 'com.example.Setup::brokenSetup'",
    )
    .bind(run_uuid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(broken.0, "Broken");

    let att_count: (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*)::bigint FROM attachments
           WHERE project_id = $1 AND entity_type = 'result' AND kind = 'log'"#,
    )
    .bind(uuid::Uuid::parse_str(&project_id).unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(att_count.0 >= 1, "system-out stored as log attachment");

    // Plain JUnit without retries → single attempt (trigger default).
    let plain = r#"<?xml version="1.0"?><testsuite name="s" tests="1">
      <testcase name="ok" classname="t" time="0.1"/>
    </testsuite>"#;
    let plain_ingest: Value = client
        .post(format!("{base}/api/v1/runs/{run_id}/ingest"))
        .json(&serde_json::json!({
            "format": "junit",
            "content": plain,
            "source": "junit"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(plain_ingest["inserted"], 1);
    let plain_attempts: (i64,) = sqlx::query_as(
        r#"SELECT COUNT(ra.id)::bigint FROM test_results tr
           JOIN result_attempts ra ON ra.result_id = tr.id
           WHERE tr.run_id = $1 AND tr.external_id = 't::ok'"#,
    )
    .bind(run_uuid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(plain_attempts.0, 1);
}

#[tokio::test]
async fn vulyk_json_attempts_and_screenshot_attachment() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let (project_id, run_id) = seed_ci_run(&client, &base).await;
    let pool = vulyk_api::db::connect(&std::env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();
    let run_uuid = uuid::Uuid::parse_str(&run_id).unwrap();

    let content = include_str!("fixtures/ingest/vulyk_attempts.json");
    let resp = client
        .post(format!("{base}/api/v1/runs/{run_id}/ingest"))
        .json(&serde_json::json!({
            "format": "vulyk_json",
            "content": content,
            "source": "vulyk"
        }))
        .send()
        .await
        .unwrap();
    let status = resp.status();
    let ingest: Value = resp.json().await.unwrap();
    assert!(status.is_success(), "ingest status={status} body={ingest}");
    assert!(
        ingest["inserted"].as_i64().unwrap_or(0) >= 3,
        "ingest={ingest}"
    );

    let retry: (uuid::Uuid, String, i64) = sqlx::query_as(
        r#"SELECT tr.id, tr.status, COUNT(ra.id)::bigint
           FROM test_results tr
           JOIN result_attempts ra ON ra.result_id = tr.id
           WHERE tr.run_id = $1 AND tr.external_id = 'suite::retry-pass'
           GROUP BY tr.id, tr.status"#,
    )
    .bind(run_uuid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(retry.1, "Passed");
    assert_eq!(retry.2, 2);

    let step_count: (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*)::bigint FROM result_attempt_steps s
           JOIN result_attempts ra ON ra.id = s.attempt_id
           WHERE ra.result_id = $1"#,
    )
    .bind(retry.0)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(step_count.0 >= 2);

    let atts: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/attachments?entity_type=result"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let items = atts.as_array().expect("attachments array");
    let shot = items
        .iter()
        .find(|a| a["filename"] == "failure.png")
        .expect("screenshot attachment");
    assert_eq!(shot["kind"], "screenshot");

    // Two parameter variants stay separate result rows.
    let variants: (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*)::bigint FROM test_results
           WHERE run_id = $1 AND external_id IN ('suite::param-a', 'suite::param-b')"#,
    )
    .bind(run_uuid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(variants.0, 2);
}
