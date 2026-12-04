//! #322: run report timeline attempt bars.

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

#[tokio::test]
async fn timeline_returns_attempt_bars_with_retries_and_filter() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }

    let base = spawn_app().await;
    let client = reqwest::Client::new();

    let key = format!(
        "T{}",
        uuid::Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    );
    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&serde_json::json!({
            "key": key,
            "name": "Timeline Project",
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

    let suite: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/suites"))
        .json(&serde_json::json!({ "name": "Pay", "sort_order": 0 }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let suite_id = suite["id"].as_str().unwrap();

    let case: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/cases"))
        .json(&serde_json::json!({
            "key": format!("{key}-1"),
            "title": "Checkout",
            "suite_id": suite_id,
            "priority": "high",
            "status": "ready",
            "steps": [{ "action": "Pay", "expected_result": "OK" }],
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let case_id = case["case"]["id"]
        .as_str()
        .unwrap_or_else(|| case["id"].as_str().unwrap());

    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&serde_json::json!({
            "name": "Timeline run",
            "source": "ci",
            "include_all_cases": true,
            "start": true,
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let run_id = run["run"]["id"]
        .as_str()
        .unwrap_or_else(|| run["id"].as_str().unwrap());

    client
        .post(format!("{base}/api/v1/runs/{run_id}/results:bulk"))
        .json(&serde_json::json!({
            "results": [{
                "case_id": case_id,
                "status": "Passed",
                "message": "ok after retry",
                "attempts": [
                    {
                        "attempt_index": 0,
                        "status": "Failed",
                        "message": "timeout",
                        "started_at": "2026-12-01T10:00:00Z",
                        "finished_at": "2026-12-01T10:00:02Z",
                        "duration_ms": 2000,
                        "host": "ci-1",
                        "thread": "worker-a",
                    },
                    {
                        "attempt_index": 1,
                        "status": "Passed",
                        "message": "ok",
                        "started_at": "2026-12-01T10:00:05Z",
                        "finished_at": "2026-12-01T10:00:06Z",
                        "duration_ms": 1000,
                        "host": "ci-1",
                        "thread": "worker-a",
                    }
                ]
            }]
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    let timeline: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/runs/{run_id}/timeline"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();

    assert_eq!(timeline["run_id"], run_id);
    assert_eq!(timeline["has_timings"], true);
    assert_eq!(timeline["total_attempts"], 2);
    let bars = timeline["bars"].as_array().unwrap();
    assert_eq!(bars.len(), 2);
    assert!(bars.iter().all(|b| b["is_retry"] == true));
    assert_eq!(bars[0]["host"], "ci-1");
    assert_eq!(bars[0]["thread"], "worker-a");

    let filtered: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/runs/{run_id}/timeline?min_duration_ms=1500"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let filtered_bars = filtered["bars"].as_array().unwrap();
    assert_eq!(filtered_bars.len(), 1);
    assert_eq!(filtered_bars[0]["attempt_index"], 0);
    assert_eq!(filtered["total_attempts"], 1);
}
