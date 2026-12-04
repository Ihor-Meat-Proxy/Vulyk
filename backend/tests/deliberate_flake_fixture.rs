//! #325: ingest deliberate CTRF flake fixtures and assert flaky vs stable via API.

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
        "DF{}",
        uuid::Uuid::new_v4().simple().to_string()[..5].to_uppercase()
    );
    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&serde_json::json!({
            "key": key,
            "name": "Deliberate flake",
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
    project["id"].as_str().unwrap().to_string()
}

async fn open_run(client: &reqwest::Client, base: &str, project_id: &str, name: &str) -> String {
    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&serde_json::json!({
            "name": name,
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
    run["run"]["id"]
        .as_str()
        .unwrap_or_else(|| run["id"].as_str().unwrap())
        .to_string()
}

async fn ingest_ctrf(
    client: &reqwest::Client,
    base: &str,
    run_id: &str,
    content: &str,
) -> Value {
    client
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
        .unwrap()
}

#[tokio::test]
async fn deliberate_flake_fixture_marks_expected_identities() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }

    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base).await;

    let run1 = open_run(&client, &base, &project_id, "flake-run-1").await;
    let r1 = ingest_ctrf(
        &client,
        &base,
        &run1,
        include_str!("fixtures/flake/run1.ctrf.json"),
    )
    .await;
    assert!(r1["inserted"].as_i64().unwrap_or(0) >= 8, "{r1}");

    let run2 = open_run(&client, &base, &project_id, "flake-run-2").await;
    let r2 = ingest_ctrf(
        &client,
        &base,
        &run2,
        include_str!("fixtures/flake/run2.ctrf.json"),
    )
    .await;
    assert!(r2["inserted"].as_i64().unwrap_or(0) >= 9, "{r2}");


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

    let titles: Vec<&str> = flaky["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["title"].as_str().unwrap_or(""))
        .collect();

    assert!(
        titles.iter().any(|t| t.contains("flip cross-run")),
        "cross-run flip: {titles:?}"
    );
    assert!(
        titles.iter().any(|t| t.contains("retry flake")),
        "retry flake: {titles:?}"
    );
    assert!(
        !titles.iter().any(|t| *t == "always pass"),
        "stable pass listed: {titles:?}"
    );
    assert!(
        !titles.iter().any(|t| *t == "always fail"),
        "stable fail listed: {titles:?}"
    );
    assert!(
        !titles.iter().any(|t| t.contains("one-shot fail")),
        "one-shot fail should not be flaky: {titles:?}"
    );
    assert!(
        !titles.iter().any(|t| t.contains("broken setup")),
        "always-broken not flaky: {titles:?}"
    );
    assert!(
        !titles.iter().any(|t| t.contains("skipped")),
        "skipped not flaky: {titles:?}"
    );

    // Parameter variants get separate identities; at least one param variant is flaky.
    let param_rows: Vec<&Value> = flaky["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["title"].as_str().unwrap_or("").contains("param variant"))
        .collect();
    assert!(
        !param_rows.is_empty(),
        "expected param variant flaky rows: {flaky}"
    );
    let keys: Vec<&str> = param_rows
        .iter()
        .map(|c| c["identity_key"].as_str().unwrap_or(""))
        .collect();
    assert!(
        keys.iter().any(|k| !k.is_empty()),
        "identity_key set for params: {keys:?}"
    );

    // Broken → Test defects category on run 2.
    let cats: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/categories?run_id={run2}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let names: Vec<&str> = cats["categories"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert!(
        names.contains(&"Test defects"),
        "broken setup → Test defects: {names:?}"
    );
}
