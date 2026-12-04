//! #316: result attempts backfill, multi-attempt insert, attachment kinds.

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

async fn seed_project_case_run(
    client: &reqwest::Client,
    base: &str,
) -> (String, String, String, String) {
    let key = format!(
        "A{}",
        uuid::Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    );
    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&serde_json::json!({
            "key": key,
            "name": "Attempts Project",
            "description": "result attempts"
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
            "name": "Attempts run",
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
    let item_id = run["items"][0]["item"]["id"].as_str().unwrap().to_string();
    (project_id, case_id, run_id, item_id)
}

#[tokio::test]
async fn single_attempt_backfill_on_execute_and_expand() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let (project_id, case_id, run_id, item_id) = seed_project_case_run(&client, &base).await;

    let executed: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/runs/{run_id}/results/execute"
        ))
        .json(&serde_json::json!({
            "run_item_id": item_id,
            "status": "Passed",
            "message": "ok",
            "elapsed_ms": 42
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let result_id = executed["result"]["id"].as_str().unwrap();

    let expand: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/runs/{run_id}/cases/{case_id}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();

    let attempts = expand["attempts"].as_array().expect("attempts array");
    assert_eq!(attempts.len(), 1, "backfill/default attempt");
    assert_eq!(attempts[0]["attempt"]["attempt_index"], 0);
    assert_eq!(attempts[0]["attempt"]["status"], "Passed");
    assert_eq!(attempts[0]["attempt"]["result_id"], result_id);
    assert_eq!(attempts[0]["attempt"]["duration_ms"], 42);
}

#[tokio::test]
async fn multi_attempt_insert_preserves_order_status_timings() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let database_url = std::env::var("DATABASE_URL").unwrap();
    let pool = vulyk_api::db::connect(&database_url).await.unwrap();
    vulyk_api::db::migrate(&pool).await.unwrap();

    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let (project_id, case_id, run_id, item_id) = seed_project_case_run(&client, &base).await;

    let executed: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/runs/{run_id}/results/execute"
        ))
        .json(&serde_json::json!({
            "run_item_id": item_id,
            "status": "Failed",
            "message": "first fail"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let result_id = uuid::Uuid::parse_str(executed["result"]["id"].as_str().unwrap()).unwrap();

    let started = chrono::Utc::now();
    let attempts = vec![
        vulyk_api::models::CreateResultAttempt {
            attempt_index: 0,
            status: "Failed".into(),
            started_at: Some(started),
            finished_at: Some(started + chrono::Duration::milliseconds(100)),
            duration_ms: Some(100),
            message: "assertion failed".into(),
            trace: "stack-1".into(),
            host: Some("ci-1".into()),
            thread: Some("worker-0".into()),
            steps: vec![],
        },
        vulyk_api::models::CreateResultAttempt {
            attempt_index: 1,
            status: "Passed".into(),
            started_at: Some(started + chrono::Duration::milliseconds(200)),
            finished_at: Some(started + chrono::Duration::milliseconds(250)),
            duration_ms: Some(50),
            message: "retry ok".into(),
            trace: String::new(),
            host: Some("ci-1".into()),
            thread: Some("worker-0".into()),
            steps: vec![],
        },
    ];
    let stored =
        vulyk_api::services::result_attempts::replace_attempts(&pool, result_id, &attempts)
            .await
            .expect("replace attempts");
    assert_eq!(stored.len(), 2);
    assert_eq!(stored[0].status, "Failed");
    assert_eq!(stored[1].status, "Passed");
    assert_eq!(
        vulyk_api::services::result_attempts::final_attempt(&stored)
            .unwrap()
            .attempt_index,
        1
    );

    let expand: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/runs/{run_id}/cases/{case_id}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let got = expand["attempts"].as_array().unwrap();
    assert_eq!(got.len(), 2);
    assert_eq!(got[0]["attempt"]["status"], "Failed");
    assert_eq!(got[0]["attempt"]["trace"], "stack-1");
    assert_eq!(got[0]["attempt"]["host"], "ci-1");
    assert_eq!(got[1]["attempt"]["status"], "Passed");
    assert_eq!(got[1]["attempt"]["duration_ms"], 50);
}

#[tokio::test]
async fn attachment_kind_round_trip() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let (project_id, _case_id, run_id, item_id) = seed_project_case_run(&client, &base).await;

    let executed: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/runs/{run_id}/results/execute"
        ))
        .json(&serde_json::json!({
            "run_item_id": item_id,
            "status": "Failed",
            "message": "boom"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let result_id = executed["result"]["id"].as_str().unwrap();

    let png_b64 = {
        // 1x1 PNG
        use base64::Engine as _;
        base64::engine::general_purpose::STANDARD.encode([
            0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00,
            0x00, 0x90, 0x77, 0x53, 0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x08,
            0xd7, 0x63, 0xf8, 0xcf, 0xc0, 0x00, 0x00, 0x00, 0x03, 0x00, 0x01, 0x00, 0x05, 0xfe,
            0xd4, 0xef, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
        ])
    };

    let created: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/attachments"))
        .json(&serde_json::json!({
            "entity_type": "result",
            "entity_id": result_id,
            "filename": "failure.png",
            "content_type": "image/png",
            "content_base64": png_b64,
            "kind": "screenshot"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(created["kind"], "screenshot");

    let listed: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/attachments?entity_type=result&entity_id={result_id}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let items = listed.as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["kind"], "screenshot");
    assert_eq!(items[0]["filename"], "failure.png");

    // Inference when kind omitted
    let inferred: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/attachments"))
        .json(&serde_json::json!({
            "entity_type": "result",
            "entity_id": result_id,
            "filename": "out.log",
            "content_type": "text/plain",
            "content_base64": base64::Engine::encode(
                &base64::engine::general_purpose::STANDARD,
                b"hello"
            )
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(inferred["kind"], "log");
}

#[tokio::test]
async fn identity_key_helper_and_schema_columns_exist_after_migrate() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let database_url = std::env::var("DATABASE_URL").unwrap();
    let pool = vulyk_api::db::connect(&database_url).await.unwrap();
    vulyk_api::db::migrate(&pool).await.unwrap();

    let params = vec![vulyk_api::models::ResultParameter {
        name: "browser".into(),
        value: "chrome".into(),
        excluded: false,
    }];
    let key = vulyk_api::models::build_identity_key("DEMO-1", &params);
    assert!(key.starts_with("DEMO-1#"));

    // Upgrade-from-previous-schema path: columns/tables present after migrate.
    let attempt_table: bool = sqlx::query_scalar(
        r#"SELECT EXISTS (
            SELECT 1 FROM information_schema.tables
            WHERE table_name = 'result_attempts'
        )"#,
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(attempt_table);

    let kind_col: bool = sqlx::query_scalar(
        r#"SELECT EXISTS (
            SELECT 1 FROM information_schema.columns
            WHERE table_name = 'attachments' AND column_name = 'kind'
        )"#,
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(kind_col);

    let identity_col: bool = sqlx::query_scalar(
        r#"SELECT EXISTS (
            SELECT 1 FROM information_schema.columns
            WHERE table_name = 'test_results' AND column_name = 'identity_key'
        )"#,
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(identity_col);
}
