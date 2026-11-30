//! Clone case endpoint (#240): copy fields/steps/tags/CFs, new key, RBAC.

use std::time::Duration;

use reqwest::StatusCode;
use serde_json::{json, Value};
use uuid::Uuid;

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

fn uniq(prefix: &str) -> String {
    format!(
        "{prefix}{}",
        Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    )
}

async fn create_project(client: &reqwest::Client, base: &str, name: &str) -> String {
    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&json!({ "key": uniq("CL"), "name": name }))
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
async fn clone_case_copies_fields_steps_tags_and_allocates_new_key() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, _pool) = spawn_app(false).await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base, "Clone case").await;

    let suite: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/suites"))
        .json(&json!({ "name": "Folder A" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let suite_id = suite["id"].as_str().unwrap();

    let shared: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/shared-steps"))
        .json(&json!({
            "name": "Login block",
            "lines": [
                { "action": "Open login", "expected_result": "Form" },
                { "action": "Submit", "expected_result": "Home" }
            ]
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let shared_id = shared["id"].as_str().unwrap();

    let callee: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/cases"))
        .json(&json!({
            "title": "Callee case",
            "steps": [{ "action": "Callee step", "expected_result": "ok" }]
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let callee_id = callee["case"]["id"].as_str().unwrap();

    let source: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/cases"))
        .json(&json!({
            "title": "Source case",
            "suite_id": suite_id,
            "description": "Desc text",
            "precondition": "Precondition text",
            "priority": "high",
            "status": "ready",
            "tag_names": ["clone-me", "smoke"],
            "automation_id": "unique-auto-id",
            "external_key": "EXT-1",
            "steps": [
                { "action": "Plain step", "expected_result": "Done", "data": "x" },
                { "shared_step_id": shared_id },
                { "called_case_id": callee_id }
            ]
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let source_id = source["case"]["id"].as_str().unwrap();
    let source_key = source["case"]["key"].as_str().unwrap();
    assert_eq!(source["steps"].as_array().unwrap().len(), 4);

    let cloned: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/cases/{source_id}/clone"
        ))
        .json(&json!({}))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();

    let clone_case = &cloned["case"];
    assert_ne!(clone_case["id"], source_id);
    assert_ne!(clone_case["key"], source_key);
    assert_eq!(clone_case["title"], "Source case (copy)");
    assert_eq!(clone_case["description"], "Desc text");
    assert_eq!(clone_case["precondition"], "Precondition text");
    assert_eq!(clone_case["priority"], "high");
    assert_eq!(clone_case["status"], "ready");
    assert_eq!(clone_case["suite_id"], suite_id);
    assert!(
        clone_case["automation_id"].is_null(),
        "automation_id must not be copied"
    );
    assert!(
        clone_case["external_key"].is_null(),
        "external_key must not be copied"
    );

    let tags = cloned["tags"].as_array().unwrap();
    let names: Vec<&str> = tags.iter().filter_map(|t| t["name"].as_str()).collect();
    assert!(names.contains(&"clone-me"));
    assert!(names.contains(&"smoke"));

    let steps = cloned["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 4);
    assert_eq!(steps[0]["action"], "Plain step");
    assert_eq!(steps[0]["data"], "x");
    assert_eq!(steps[1]["shared_step_id"], shared_id);
    assert_eq!(steps[2]["shared_step_id"], shared_id);
    assert_eq!(steps[3]["called_case_id"], callee_id);

    // Optional suite override
    let other_suite: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/suites"))
        .json(&json!({ "name": "Folder B" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let other_suite_id = other_suite["id"].as_str().unwrap();
    let moved: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/cases/{source_id}/clone"
        ))
        .json(&json!({ "suite_id": other_suite_id }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(moved["case"]["suite_id"], other_suite_id);
}

#[tokio::test]
async fn clone_case_not_found() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, _pool) = spawn_app(false).await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base, "Clone 404").await;
    let missing = Uuid::new_v4();
    let resp = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/cases/{missing}/clone"
        ))
        .json(&json!({}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn clone_case_forbidden_for_viewer() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, pool) = spawn_app(true).await;
    let client = reqwest::Client::new();
    // Unique per call so CodeQL does not flag a hard-coded credential.
    let password = format!("clone-{}", Uuid::new_v4());

    let admin_email = format!("clone-admin-{}@example.com", Uuid::new_v4().simple());
    let hash = vulyk_api::auth::hash_password(&password).expect("hash");
    let _: Uuid = sqlx::query_scalar(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, $2, $3, TRUE)
           RETURNING id"#,
    )
    .bind(&admin_email)
    .bind("Clone Admin")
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
        .json(&json!({ "key": uniq("CV"), "name": "Clone viewer" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let project_id = project["id"].as_str().unwrap();

    let source: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/cases"))
        .header("Authorization", format!("Bearer {admin_token}"))
        .json(&json!({ "title": "Locked source" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let source_id = source["case"]["id"].as_str().unwrap();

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

    let denied = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/cases/{source_id}/clone"
        ))
        .header("Authorization", format!("Bearer {viewer_token}"))
        .json(&json!({}))
        .send()
        .await
        .unwrap();
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);
}
