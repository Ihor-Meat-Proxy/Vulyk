//! AI review queue API (#246): provenance, listing, similar, bulk accept/reject.

use std::time::Duration;

use serde_json::{json, Value};
use uuid::Uuid;
use vulyk_api::auth::hash_password;

async fn spawn_app(auth_required: bool) -> (String, sqlx::PgPool) {
    std::env::set_var("VULYK_LLM_MOCK", "1");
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
            jwt_secret: "test-secret-review-queue".into(),
            jwt_ttl_hours: 12,
            session_ttl_hours: 24,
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

fn uniq(prefix: &str) -> String {
    format!(
        "{prefix}{}",
        Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    )
}

fn test_password() -> String {
    format!("Pw-{}", Uuid::new_v4())
}

async fn create_project(client: &reqwest::Client, base: &str, name: &str) -> String {
    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&json!({ "key": uniq("RQ"), "name": name }))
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

async fn insert_user(pool: &sqlx::PgPool, email: &str, password: &str, is_admin: bool) -> Uuid {
    let hash = hash_password(password).expect("hash");
    sqlx::query_scalar(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, $2, $3, $4) RETURNING id"#,
    )
    .bind(email)
    .bind("Review Queue User")
    .bind(hash)
    .bind(is_admin)
    .fetch_one(pool)
    .await
    .expect("insert user")
}

async fn login(client: &reqwest::Client, base: &str, email: &str, password: &str) -> String {
    let body: Value = client
        .post(format!("{base}/api/v1/auth/login"))
        .json(&json!({ "email": email, "password": password }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    body["token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn requirements_chat_provenance_queue_similar_and_bulk() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }

    let (base, _pool) = spawn_app(false).await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base, "Review Queue").await;

    let cfg: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/llm/configs"))
        .json(&json!({
            "provider": "mock",
            "name": "Mock RQ",
            "model": "mock-1",
            "is_default": true
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let config_id = cfg["id"].as_str().unwrap();

    let gen: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/generate-cases"
        ))
        .json(&json!({
            "requirements_text": "Users can reset their password via email link",
            "count": 1,
            "persist": true,
            "config_id": config_id
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(gen["provider"], "mock");
    assert_eq!(gen["persisted"].as_array().unwrap().len(), 1);
    let req_case = &gen["persisted"][0];
    let req_case_id = req_case["case"]["id"].as_str().unwrap();
    let req_title = req_case["case"]["title"].as_str().unwrap();
    let req_gen = &req_case["generation"];
    assert_eq!(req_gen["source"], "requirements");
    assert_eq!(req_gen["llm_provider"], "mock");
    assert_eq!(req_gen["llm_model"], "mock-1");
    assert_eq!(req_gen["llm_config_id"], config_id);
    // Git host field stays empty for requirements path.
    assert_eq!(req_gen["provider"], "");

    // Seed a ready neighbor with the same title to exercise duplicate warning.
    let existing: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/cases"))
        .json(&json!({
            "title": req_title,
            "description": "baseline neighbor",
            "status": "ready",
            "priority": "medium",
            "steps": [{ "action": "Open app", "expected_result": "Loads" }]
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let existing_id = existing["case"]["id"].as_str().unwrap();

    let chat: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/chat/confirm"
        ))
        .json(&json!({
            "provider": "mock",
            "model": "mock-1",
            "config_id": config_id,
            "proposal": {
                "placement": {
                    "project_id": project_id,
                    "folder_id": null,
                    "folder_path": "/",
                    "new_folder_name": null,
                    "reason": "test"
                },
                "cases": [{
                    "title": "Chat drafted login case",
                    "description": "from chat",
                    "precondition": "",
                    "priority": "high",
                    "tags": [],
                    "steps": [{ "action": "Login", "expected_result": "OK" }]
                }],
                "requirements": [],
                "links": []
            }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(chat["cases"].as_array().unwrap().len(), 1);
    let chat_case = &chat["cases"][0];
    let chat_case_id = chat_case["case"]["id"].as_str().unwrap();
    assert_eq!(chat_case["generation"]["source"], "chat");
    assert_eq!(chat_case["generation"]["llm_provider"], "mock");
    assert_eq!(chat_case["generation"]["llm_model"], "mock-1");
    assert_eq!(chat_case["generation"]["llm_config_id"], config_id);

    let queue: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/llm/review-queue"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(queue["total"].as_i64().unwrap() >= 2);
    let items = queue["items"].as_array().unwrap();
    assert!(items
        .iter()
        .any(|i| i["generation"]["source"] == "requirements"));
    assert!(items.iter().any(|i| i["generation"]["source"] == "chat"));

    let filtered: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/llm/review-queue?source=requirements&model=mock-1"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(filtered["total"].as_i64().unwrap() >= 1);
    for item in filtered["items"].as_array().unwrap() {
        assert_eq!(item["generation"]["source"], "requirements");
        assert_eq!(item["generation"]["llm_model"], "mock-1");
    }

    // Existing ready case should not appear in the draft review queue.
    assert!(!items
        .iter()
        .any(|i| i["case"]["id"].as_str() == Some(existing_id)));

    let similar: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/cases/{req_case_id}/similar"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(similar["case_id"], req_case_id);
    let neighbors = similar["neighbors"].as_array().unwrap();
    assert!(
        !neighbors.is_empty(),
        "expected at least one similar neighbor"
    );
    let hit = neighbors
        .iter()
        .find(|n| n["case"]["id"].as_str() == Some(existing_id))
        .expect("existing case should be a neighbor");
    assert!(hit["duplicate_warning"].as_bool().unwrap());
    assert!(!hit["field_diffs"].as_array().unwrap().is_empty());

    let accept: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/review-queue/bulk"
        ))
        .json(&json!({
            "action": "accept",
            "items": [{
                "case_id": req_case_id,
                "title": "Accepted reset password case",
                "steps": [
                    { "action": "Request reset", "expected_result": "Email sent" }
                ]
            }]
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(accept["action"], "accept");
    assert_eq!(accept["affected"], 1);

    let accepted: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/cases/{req_case_id}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(accepted["case"]["status"], "ready");
    assert_eq!(accepted["case"]["title"], "Accepted reset password case");
    assert_eq!(accepted["steps"][0]["action"], "Request reset");

    let reject: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/review-queue/bulk"
        ))
        .json(&json!({
            "action": "reject",
            "items": [{ "case_id": chat_case_id }]
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(reject["action"], "reject");
    assert_eq!(reject["affected"], 1);

    let gone = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/cases/{chat_case_id}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(gone.status(), 404);

    let queue_after: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/llm/review-queue"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let remaining = queue_after["items"].as_array().unwrap();
    assert!(!remaining
        .iter()
        .any(|i| i["case"]["id"].as_str() == Some(req_case_id)));
    assert!(!remaining
        .iter()
        .any(|i| i["case"]["id"].as_str() == Some(chat_case_id)));
}

#[tokio::test]
async fn review_queue_bulk_requires_edit_or_delete_permission() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }

    let (base, pool) = spawn_app(true).await;
    let client = reqwest::Client::new();

    let admin_email = format!("rq-admin+{}@example.com", Uuid::new_v4().simple());
    let admin_pw = test_password();
    let _admin_id = insert_user(&pool, &admin_email, &admin_pw, true).await;
    let admin_token = login(&client, &base, &admin_email, &admin_pw).await;

    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .bearer_auth(&admin_token)
        .json(&json!({ "key": uniq("RA"), "name": "RQ Auth" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let project_id = project["id"].as_str().unwrap();

    let viewer_email = format!("rq-viewer+{}@example.com", Uuid::new_v4().simple());
    let viewer_pw = test_password();
    let user: Value = client
        .post(format!("{base}/api/v1/users"))
        .bearer_auth(&admin_token)
        .json(&json!({
            "email": viewer_email,
            "password": viewer_pw,
            "display_name": "Viewer"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let user_id = user["id"].as_str().unwrap();
    client
        .post(format!("{base}/api/v1/projects/{project_id}/memberships"))
        .bearer_auth(&admin_token)
        .json(&json!({ "user_id": user_id, "role": "viewer" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    let viewer_token = login(&client, &base, &viewer_email, &viewer_pw).await;

    let gen: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/generate-cases"
        ))
        .bearer_auth(&admin_token)
        .json(&json!({
            "requirements_text": "Auth-gated generation",
            "count": 1,
            "persist": true
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let case_id = gen["persisted"][0]["case"]["id"].as_str().unwrap();

    let forbidden_accept = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/review-queue/bulk"
        ))
        .bearer_auth(&viewer_token)
        .json(&json!({
            "action": "accept",
            "items": [{ "case_id": case_id }]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(forbidden_accept.status(), 403);

    let forbidden_reject = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/review-queue/bulk"
        ))
        .bearer_auth(&viewer_token)
        .json(&json!({
            "action": "reject",
            "items": [{ "case_id": case_id }]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(forbidden_reject.status(), 403);

    // Viewer can still list the queue.
    let queue = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/llm/review-queue"
        ))
        .bearer_auth(&viewer_token)
        .send()
        .await
        .unwrap();
    assert_eq!(queue.status(), 200);
}

#[tokio::test]
async fn generate_cases_warns_and_skips_near_duplicates() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }

    let (base, _pool) = spawn_app(false).await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base, "Generate Dup Warn").await;

    let cfg: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/llm/configs"))
        .json(&json!({
            "provider": "mock",
            "name": "Mock Dup",
            "model": "mock-1",
            "is_default": true
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let config_id = cfg["id"].as_str().unwrap();

    let req_text = "Users can reset passwords via email for duplicate check";
    let first: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/generate-cases"
        ))
        .json(&json!({
            "requirements_text": req_text,
            "count": 1,
            "persist": true,
            "config_id": config_id
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(first["persisted"].as_array().unwrap().len(), 1);
    assert!(first["similar_warnings"]
        .as_array()
        .unwrap_or(&vec![])
        .is_empty());

    let skipped: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/generate-cases"
        ))
        .json(&json!({
            "requirements_text": req_text,
            "count": 1,
            "persist": true,
            "skip_similar": true,
            "config_id": config_id
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(skipped["persisted"].as_array().unwrap().len(), 0);
    let warnings = skipped["similar_warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0]["skipped"].as_bool().unwrap());
    assert!(warnings[0]["score"].as_f64().unwrap() >= 0.85);

    let warned: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/generate-cases"
        ))
        .json(&json!({
            "requirements_text": req_text,
            "count": 1,
            "persist": true,
            "skip_similar": false,
            "config_id": config_id
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(warned["persisted"].as_array().unwrap().len(), 1);
    let warnings = warned["similar_warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1);
    assert!(!warnings[0]["skipped"].as_bool().unwrap());
}
