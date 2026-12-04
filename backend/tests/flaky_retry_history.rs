//! #319: retry-aware flaky scoring + lookback history.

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

async fn create_project(client: &reqwest::Client, base: &str) -> String {
    let key = format!(
        "F{}",
        uuid::Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    );
    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&serde_json::json!({ "key": key, "name": "Flaky scoring" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    project["id"].as_str().unwrap().to_string()
}

async fn create_case(
    client: &reqwest::Client,
    base: &str,
    project_id: &str,
    title: &str,
) -> String {
    let case: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/cases"))
        .json(&serde_json::json!({
            "title": title,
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
    case["case"]["id"].as_str().unwrap().to_string()
}

async fn post_run_results(
    client: &reqwest::Client,
    base: &str,
    project_id: &str,
    name: &str,
    results: Value,
) -> String {
    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&serde_json::json!({
            "name": name,
            "source": "api",
            "status": "completed"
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
    client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/runs/{run_id}/results"
        ))
        .json(&serde_json::json!({ "results": results }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    run_id
}

#[tokio::test]
async fn flaky_detects_cross_run_and_in_run_retry_not_stable() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base).await;

    let flip = create_case(&client, &base, &project_id, "cross-run flip").await;
    let stable_pass = create_case(&client, &base, &project_id, "always pass").await;
    let stable_fail = create_case(&client, &base, &project_id, "always fail").await;
    let retry = create_case(&client, &base, &project_id, "retry fail then pass").await;

    // Cross-run flip: P → F → P
    for (name, status) in [("r1", "passed"), ("r2", "failed"), ("r3", "passed")] {
        post_run_results(
            &client,
            &base,
            &project_id,
            name,
            serde_json::json!([
                { "case_id": flip, "status": status, "external_id": format!("flip::{name}") },
                { "case_id": stable_pass, "status": "passed", "external_id": format!("pass::{name}") },
                { "case_id": stable_fail, "status": "failed", "external_id": format!("fail::{name}") },
            ]),
        )
        .await;
    }

    // In-run retry via results:bulk (supports attempts dual-write).
    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&serde_json::json!({
            "name": "retry-run",
            "source": "api",
            "status": "completed"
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
    client
        .post(format!("{base}/api/v1/runs/{run_id}/results:bulk"))
        .json(&serde_json::json!({
            "results": [{
                "case_id": retry,
                "status": "Passed",
                "external_id": "retry::once",
                "attempts": [
                    { "attempt_index": 0, "status": "Failed", "message": "assert" },
                    { "attempt_index": 1, "status": "Passed" }
                ]
            }]
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    let pool = vulyk_api::db::connect(&std::env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();
    let attempt_n: (i64,) = sqlx::query_as(
        r#"SELECT COUNT(ra.id)::bigint FROM test_results tr
           JOIN result_attempts ra ON ra.result_id = tr.id
           WHERE tr.run_id = $1 AND tr.external_id = 'retry::once'"#,
    )
    .bind(uuid::Uuid::parse_str(&run_id).unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(attempt_n.0, 2);

    let flaky: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/flaky?lookback_runs=20"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let cases = flaky["cases"].as_array().unwrap();
    let ids: Vec<&str> = cases.iter().filter_map(|c| c["case_id"].as_str()).collect();
    assert!(ids.contains(&flip.as_str()), "cross-run flip: {flaky}");
    assert!(
        ids.contains(&retry.as_str()),
        "in-run retry should be flaky: {flaky}"
    );
    assert!(
        !ids.contains(&stable_pass.as_str()),
        "always-pass not flaky"
    );
    assert!(
        !ids.contains(&stable_fail.as_str()),
        "always-fail not flaky"
    );

    let retry_row = cases
        .iter()
        .find(|c| c["case_id"] == retry)
        .expect("retry row");
    assert!(retry_row["reasons"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r == "in_run_retry"));
    assert!(retry_row["retries"].as_i64().unwrap() >= 1);
    assert!(!retry_row["history"].as_array().unwrap().is_empty());

    // Lookback window: only the newest run → flip may drop if only one status seen.
    let narrow: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/flaky?lookback_runs=2"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(narrow["lookback_runs"], 2);

    // Dashboard + CSV still work with additive fields.
    let dash: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/dashboard"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(dash["flaky"]["cases"].as_array().is_some());

    let csv = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/export?format=csv&report=dashboard"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(csv.contains("flake_score"));
    assert!(csv.contains("instability_score"));
}
