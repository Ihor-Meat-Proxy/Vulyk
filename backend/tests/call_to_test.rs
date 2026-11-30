//! Call-to-test API (#236): placeholder at save, expand on execute, depth/cycle/guards.

use std::time::Duration;

use reqwest::StatusCode;
use serde_json::{json, Value};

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

fn uniq(prefix: &str) -> String {
    format!(
        "{prefix}{}",
        uuid::Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    )
}

async fn create_project(client: &reqwest::Client, base: &str, name: &str) -> String {
    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&json!({ "key": uniq("CT"), "name": name }))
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

async fn create_case_with_steps(
    client: &reqwest::Client,
    base: &str,
    project_id: &str,
    title: &str,
    steps: Value,
) -> Value {
    client
        .post(format!("{base}/api/v1/projects/{project_id}/cases"))
        .json(&json!({ "title": title, "steps": steps }))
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
async fn call_to_test_stores_placeholder_and_expands_on_run_item() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base, "Call to test").await;

    let callee = create_case_with_steps(
        &client,
        &base,
        &project_id,
        "Login helper",
        json!([
            { "action": "Open login", "expected_result": "Form" },
            { "action": "Submit", "expected_result": "Dashboard", "data": "admin" }
        ]),
    )
    .await;
    let callee_id = callee["case"]["id"].as_str().unwrap().to_string();

    let caller = create_case_with_steps(
        &client,
        &base,
        &project_id,
        "Uses login",
        json!([
            { "action": "Pre" },
            { "called_case_id": callee_id, "action": "ignored" },
            { "action": "Post" }
        ]),
    )
    .await;
    let caller_id = caller["case"]["id"].as_str().unwrap().to_string();
    let steps = caller["steps"].as_array().unwrap();
    assert_eq!(
        steps.len(),
        3,
        "call stores one placeholder, not expanded at save"
    );
    assert!(steps[0].get("called_case_id").is_none());
    assert_eq!(steps[1]["called_case_id"], callee_id.as_str());
    assert_eq!(steps[1]["action"], "");
    assert!(steps[2].get("called_case_id").is_none());

    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&json!({
            "name": "expand run",
            "case_ids": [caller_id],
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
    let item_id = run["items"][0]["item"]["id"].as_str().unwrap();

    let exec: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let exec_steps = exec["steps"].as_array().unwrap();
    assert_eq!(exec_steps.len(), 4);
    assert_eq!(exec_steps[0]["action"], "Pre");
    assert_eq!(exec_steps[1]["action"], "Open login");
    assert_eq!(exec_steps[2]["action"], "Submit");
    assert_eq!(exec_steps[2]["data"], "admin");
    assert_eq!(exec_steps[3]["action"], "Post");
    assert_eq!(
        exec_steps
            .iter()
            .map(|s| s["position"].as_i64().unwrap())
            .collect::<Vec<_>>(),
        vec![0, 1, 2, 3]
    );
    // Expanded leaves should not carry the call placeholder id.
    assert!(exec_steps.iter().all(|s| s.get("called_case_id").is_none()));
}

#[tokio::test]
async fn call_to_test_rejects_self_cross_project_both_fks_and_blocks_delete() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let project_a = create_project(&client, &base, "CTT A").await;
    let project_b = create_project(&client, &base, "CTT B").await;

    let case_a = create_case_with_steps(
        &client,
        &base,
        &project_a,
        "Case A",
        json!([{ "action": "A1" }]),
    )
    .await;
    let case_a_id = case_a["case"]["id"].as_str().unwrap().to_string();

    let self_call = client
        .put(format!(
            "{base}/api/v1/projects/{project_a}/cases/{case_a_id}"
        ))
        .json(&json!({ "steps": [{ "called_case_id": case_a_id }] }))
        .send()
        .await
        .unwrap();
    assert_eq!(self_call.status(), StatusCode::BAD_REQUEST);

    let case_b = create_case_with_steps(
        &client,
        &base,
        &project_b,
        "Case B",
        json!([{ "action": "B1" }]),
    )
    .await;
    let case_b_id = case_b["case"]["id"].as_str().unwrap().to_string();

    let cross = client
        .post(format!("{base}/api/v1/projects/{project_a}/cases"))
        .json(&json!({
            "title": "Cross",
            "steps": [{ "called_case_id": case_b_id }]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(cross.status(), StatusCode::BAD_REQUEST);

    let shared: Value = client
        .post(format!("{base}/api/v1/projects/{project_a}/shared-steps"))
        .json(&json!({ "name": "Block", "lines": [{ "action": "x" }] }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let shared_id = shared["id"].as_str().unwrap();

    let both = client
        .post(format!("{base}/api/v1/projects/{project_a}/cases"))
        .json(&json!({
            "title": "Both FKs",
            "steps": [{
                "shared_step_id": shared_id,
                "called_case_id": case_a_id
            }]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(both.status(), StatusCode::BAD_REQUEST);

    let callee = create_case_with_steps(
        &client,
        &base,
        &project_a,
        "Callee",
        json!([{ "action": "do" }]),
    )
    .await;
    let callee_id = callee["case"]["id"].as_str().unwrap().to_string();

    create_case_with_steps(
        &client,
        &base,
        &project_a,
        "Caller",
        json!([{ "called_case_id": callee_id }]),
    )
    .await;

    let blocked = client
        .delete(format!(
            "{base}/api/v1/projects/{project_a}/cases/{callee_id}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(blocked.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn call_to_test_depth_limit_and_cycle_on_execute() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base, "CTT depth").await;

    // Build chain leaf <- c5 <- c4 <- c3 <- c2 <- c1 <- root (6 calls → depth 6).
    let mut prev_id = create_case_with_steps(
        &client,
        &base,
        &project_id,
        "Leaf",
        json!([{ "action": "leaf" }]),
    )
    .await["case"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    for i in (1..=5).rev() {
        let c = create_case_with_steps(
            &client,
            &base,
            &project_id,
            &format!("Level {i}"),
            json!([{ "called_case_id": prev_id }]),
        )
        .await;
        prev_id = c["case"]["id"].as_str().unwrap().to_string();
    }

    let root = create_case_with_steps(
        &client,
        &base,
        &project_id,
        "Root deep",
        json!([{ "called_case_id": prev_id }]),
    )
    .await;
    let root_id = root["case"]["id"].as_str().unwrap().to_string();

    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&json!({
            "name": "depth run",
            "case_ids": [root_id],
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
    let item_id = run["items"][0]["item"]["id"].as_str().unwrap();

    let depth_err = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(depth_err.status(), StatusCode::BAD_REQUEST);

    // Cycle: A -> B -> A (created without self-call: update A after B exists).
    let a = create_case_with_steps(
        &client,
        &base,
        &project_id,
        "Cycle A",
        json!([{ "action": "a" }]),
    )
    .await;
    let a_id = a["case"]["id"].as_str().unwrap().to_string();
    let b = create_case_with_steps(
        &client,
        &base,
        &project_id,
        "Cycle B",
        json!([{ "called_case_id": a_id }]),
    )
    .await;
    let b_id = b["case"]["id"].as_str().unwrap().to_string();
    client
        .put(format!("{base}/api/v1/projects/{project_id}/cases/{a_id}"))
        .json(&json!({ "steps": [{ "called_case_id": b_id }] }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    let cycle_run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&json!({
            "name": "cycle run",
            "case_ids": [a_id],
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
    let cycle_run_id = cycle_run["run"]["id"].as_str().unwrap();
    let cycle_item = cycle_run["items"][0]["item"]["id"].as_str().unwrap();

    let cycle_err = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/runs/{cycle_run_id}/items/{cycle_item}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(cycle_err.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn call_to_test_depth_five_ok() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base, "CTT depth ok").await;

    // Chain of 5 calls: root -> c1 -> c2 -> c3 -> c4 -> leaf (depth 5).
    let mut prev_id = create_case_with_steps(
        &client,
        &base,
        &project_id,
        "Leaf ok",
        json!([{ "action": "leaf-ok" }]),
    )
    .await["case"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    for i in (1..=4).rev() {
        let c = create_case_with_steps(
            &client,
            &base,
            &project_id,
            &format!("Ok {i}"),
            json!([{ "called_case_id": prev_id }]),
        )
        .await;
        prev_id = c["case"]["id"].as_str().unwrap().to_string();
    }

    let root = create_case_with_steps(
        &client,
        &base,
        &project_id,
        "Root ok",
        json!([{ "called_case_id": prev_id }]),
    )
    .await;
    let root_id = root["case"]["id"].as_str().unwrap().to_string();

    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&json!({
            "name": "depth5 ok",
            "case_ids": [root_id],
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
    let item_id = run["items"][0]["item"]["id"].as_str().unwrap();

    let exec: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let exec_steps = exec["steps"].as_array().unwrap();
    assert_eq!(exec_steps.len(), 1);
    assert_eq!(exec_steps[0]["action"], "leaf-ok");
}
