//! LLM context selection (#245): preview, generate-cases extensions, presets, documents.

use std::time::Duration;

use reqwest::StatusCode;
use serde_json::{json, Value};
use uuid::Uuid;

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
        .json(&json!({ "key": uniq("LC"), "name": name }))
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

#[tokio::test]
async fn context_preview_and_generate_with_extra_fields() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, _pool) = spawn_app(false).await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base, "Context preview").await;

    let _cfg: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/llm/configs"))
        .json(&json!({
            "provider": "mock",
            "name": "Mock",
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

    let req: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/requirements"))
        .json(&json!({
            "title": "Password reset",
            "description": "Users reset passwords via email",
            "acceptance_criteria": "Email link works within 24h"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let requirement_id = req["id"].as_str().unwrap();

    let case: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/cases"))
        .json(&json!({
            "title": "Existing reset case",
            "steps": [{
                "action": "Open reset form",
                "expected_result": "Form visible"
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
    let case_id = case["case"]["id"].as_str().unwrap();

    let doc: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/documents"))
        .json(&json!({
            "name": "reset-notes.md",
            "content_type": "text/markdown",
            "content": "# Reset flow\nToken expires after one day."
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let document_id = doc["id"].as_str().unwrap();
    assert!(!doc["content"].as_str().unwrap().is_empty());

    let preview: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/context-preview"
        ))
        .json(&json!({
            "requirements_text": "Also cover lockout after failures",
            "requirement_ids": [requirement_id],
            "case_ids": [case_id],
            "document_ids": [document_id],
            "token_budget": 8000
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();

    let items = preview["items"].as_array().unwrap();
    assert!(
        items.len() >= 4,
        "expected text+req+case+doc items: {preview}"
    );
    assert!(preview["total_approx_tokens"].as_i64().unwrap() > 0);
    assert!(preview["selected_approx_tokens"].as_i64().unwrap() > 0);
    assert_eq!(preview["token_budget"].as_i64().unwrap(), 8000);
    assert!(items.iter().any(|i| i["selected"] == true));
    assert!(items.iter().any(|i| i["kind"] == "document"));
    assert!(items.iter().any(|i| i["kind"] == "case"));
    assert!(items.iter().any(|i| i["kind"] == "requirement"));

    let gen: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/generate-cases"
        ))
        .json(&json!({
            "requirements_text": "Cover password reset edge cases",
            "requirement_ids": [requirement_id],
            "case_ids": [case_id],
            "document_ids": [document_id],
            "token_budget": 4000,
            "count": 1,
            "persist": false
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
    assert!(!gen["drafts"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn context_presets_crud() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, _pool) = spawn_app(false).await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base, "Presets").await;

    let created: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/context-presets"
        ))
        .json(&json!({
            "name": "Default reset context",
            "payload": {
                "requirements_text": "Reset flows",
                "token_budget": 5000,
                "case_ids": []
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
    let preset_id = created["id"].as_str().unwrap();
    assert_eq!(created["name"], "Default reset context");
    assert_eq!(created["payload"]["token_budget"], 5000);

    let conflict = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/context-presets"
        ))
        .json(&json!({
            "name": "Default reset context",
            "payload": { "requirements_text": "dup" }
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(conflict.status(), StatusCode::CONFLICT);

    let listed: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/llm/context-presets"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(listed.as_array().unwrap().len(), 1);

    let updated: Value = client
        .put(format!(
            "{base}/api/v1/projects/{project_id}/llm/context-presets/{preset_id}"
        ))
        .json(&json!({
            "name": "Reset v2",
            "payload": { "requirements_text": "Updated", "token_budget": 6000 }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(updated["name"], "Reset v2");
    assert_eq!(updated["payload"]["token_budget"], 6000);

    let got: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/llm/context-presets/{preset_id}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(got["name"], "Reset v2");

    let del = client
        .delete(format!(
            "{base}/api/v1/projects/{project_id}/llm/context-presets/{preset_id}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(del.status(), StatusCode::NO_CONTENT);

    let missing = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/llm/context-presets/{preset_id}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn documents_upload_list_delete_and_preview_inclusion() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, _pool) = spawn_app(false).await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base, "Docs").await;

    let bad = client
        .post(format!("{base}/api/v1/projects/{project_id}/documents"))
        .json(&json!({
            "name": "x.pdf",
            "content_type": "application/pdf",
            "content": "%PDF"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status(), StatusCode::BAD_REQUEST);

    let doc: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/documents"))
        .json(&json!({
            "name": "notes.txt",
            "content": "Payment retries use exponential backoff."
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let document_id = doc["id"].as_str().unwrap().to_string();

    let list: Value = client
        .get(format!("{base}/api/v1/projects/{project_id}/documents"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list.as_array().unwrap().len(), 1);
    // List omits content body.
    assert!(
        list[0].get("content").is_none() || list[0]["content"] == "",
        "list should omit content: {}",
        list[0]
    );

    let preview: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/context-preview"
        ))
        .json(&json!({
            "document_ids": [document_id],
            "token_budget": 2000
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(preview["items"].as_array().unwrap().len(), 1);
    assert_eq!(preview["items"][0]["kind"], "document");
    assert!(preview["selected_approx_tokens"].as_i64().unwrap() > 0);

    let del = client
        .delete(format!(
            "{base}/api/v1/projects/{project_id}/documents/{document_id}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(del.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn llm_context_forbidden_for_viewer() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, pool) = spawn_app(true).await;
    let client = reqwest::Client::new();
    let password = test_password();

    let admin_email = format!("ctx-admin-{}@example.com", Uuid::new_v4().simple());
    let hash = vulyk_api::auth::hash_password(&password).expect("hash");
    let _: Uuid = sqlx::query_scalar(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, $2, $3, TRUE)
           RETURNING id"#,
    )
    .bind(&admin_email)
    .bind("Ctx Admin")
    .bind(hash)
    .fetch_one(&pool)
    .await
    .expect("insert admin");

    let admin_login: Value = client
        .post(format!("{base}/api/v1/auth/login"))
        .json(&json!({ "email": admin_email, "password": password }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let admin_token = admin_login["token"].as_str().unwrap();

    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .header("Authorization", format!("Bearer {admin_token}"))
        .json(&json!({ "key": uniq("LV"), "name": "Viewer context" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let project_id = project["id"].as_str().unwrap();

    let viewer_email = format!("viewer-{}@example.com", Uuid::new_v4().simple());
    let user: Value = client
        .post(format!("{base}/api/v1/users"))
        .header("Authorization", format!("Bearer {admin_token}"))
        .json(&json!({
            "email": viewer_email,
            "password": password,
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

    let mem = client
        .post(format!("{base}/api/v1/projects/{project_id}/memberships"))
        .header("Authorization", format!("Bearer {admin_token}"))
        .json(&json!({ "user_id": user_id, "role": "viewer" }))
        .send()
        .await
        .unwrap();
    assert!(
        mem.status().is_success(),
        "membership: {}",
        mem.text().await.unwrap_or_default()
    );

    let viewer_login: Value = client
        .post(format!("{base}/api/v1/auth/login"))
        .json(&json!({ "email": viewer_email, "password": password }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let viewer_token = viewer_login["token"].as_str().unwrap();

    let denied_preview = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/context-preview"
        ))
        .header("Authorization", format!("Bearer {viewer_token}"))
        .json(&json!({ "requirements_text": "x" }))
        .send()
        .await
        .unwrap();
    assert_eq!(denied_preview.status(), StatusCode::FORBIDDEN);

    let denied_doc = client
        .post(format!("{base}/api/v1/projects/{project_id}/documents"))
        .header("Authorization", format!("Bearer {viewer_token}"))
        .json(&json!({ "name": "a.txt", "content": "nope" }))
        .send()
        .await
        .unwrap();
    assert_eq!(denied_doc.status(), StatusCode::FORBIDDEN);

    let denied_preset = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/llm/context-presets"
        ))
        .header("Authorization", format!("Bearer {viewer_token}"))
        .json(&json!({ "name": "p", "payload": {} }))
        .send()
        .await
        .unwrap();
    assert_eq!(denied_preset.status(), StatusCode::FORBIDDEN);
}
