//! Requirement folder CRUD: rename/move, delete with move_to_parent / delete_requirements.

use std::time::Duration;

use reqwest::StatusCode;
use serde_json::{json, Value};
use uuid::Uuid;

async fn spawn_app() -> String {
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
        Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    )
}

async fn create_project(client: &reqwest::Client, base: &str) -> String {
    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&json!({ "key": uniq("RF"), "name": "Req folders" }))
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
async fn requirement_folders_rename_move_and_delete_move_to_parent() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base).await;

    let root: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/requirement-folders"
        ))
        .json(&json!({ "name": "Root", "sort_order": 0 }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let root_id = root["id"].as_str().unwrap();

    let child: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/requirement-folders"
        ))
        .json(&json!({
            "name": "Child",
            "parent_id": root_id,
            "sort_order": 0
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let child_id = child["id"].as_str().unwrap();

    let req: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/requirements"))
        .json(&json!({
            "title": "Nested requirement",
            "folder_id": child_id
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let req_id = req["id"].as_str().unwrap();

    let renamed: Value = client
        .put(format!(
            "{base}/api/v1/projects/{project_id}/requirement-folders/{child_id}"
        ))
        .json(&json!({ "name": "Child renamed" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(renamed["name"], "Child renamed");
    assert_eq!(renamed["parent_id"], root_id);

    // Reject cycle: move root under its child.
    let cycle = client
        .put(format!(
            "{base}/api/v1/projects/{project_id}/requirement-folders/{root_id}"
        ))
        .json(&json!({ "parent_id": child_id }))
        .send()
        .await
        .unwrap();
    assert_eq!(cycle.status(), StatusCode::BAD_REQUEST);

    let folders: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/requirement-folders"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let root_folder = folders
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == root_id)
        .unwrap();
    assert_eq!(root_folder["requirement_count"], 1);
    assert_eq!(root_folder["direct_requirement_count"], 0);
    let child_folder = folders
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == child_id)
        .unwrap();
    assert_eq!(child_folder["requirement_count"], 1);
    assert_eq!(child_folder["direct_requirement_count"], 1);

    // Delete child → requirement moves to root; then delete root → unfiled.
    client
        .delete(format!(
            "{base}/api/v1/projects/{project_id}/requirement-folders/{child_id}?on_nonempty=move_to_parent"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    let after_child: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/requirements/{req_id}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(after_child["folder_id"], root_id);

    client
        .delete(format!(
            "{base}/api/v1/projects/{project_id}/requirement-folders/{root_id}?on_nonempty=move_to_parent"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    let after_root: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/requirements/{req_id}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(after_root["folder_id"].is_null());
}

#[tokio::test]
async fn requirement_folders_delete_requirements_clears_contents() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base).await;

    let folder: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/requirement-folders"
        ))
        .json(&json!({ "name": "To wipe", "sort_order": 0 }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let folder_id = folder["id"].as_str().unwrap();

    let req: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/requirements"))
        .json(&json!({
            "title": "Doomed",
            "folder_id": folder_id
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let req_id = req["id"].as_str().unwrap();

    client
        .delete(format!(
            "{base}/api/v1/projects/{project_id}/requirement-folders/{folder_id}?on_nonempty=delete_requirements"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    let gone = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/requirements/{req_id}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(gone.status(), StatusCode::NOT_FOUND);

    let folders: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/requirement-folders"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(folders
        .as_array()
        .unwrap()
        .iter()
        .all(|f| f["id"] != folder_id));
}

#[tokio::test]
async fn requirement_folders_reject_cross_project_parent() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let project_a = create_project(&client, &base).await;
    let project_b = create_project(&client, &base).await;

    let foreign: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_b}/requirement-folders"
        ))
        .json(&json!({ "name": "Other project", "sort_order": 0 }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let foreign_id = foreign["id"].as_str().unwrap();

    let bad = client
        .post(format!(
            "{base}/api/v1/projects/{project_a}/requirement-folders"
        ))
        .json(&json!({
            "name": "Bad child",
            "parent_id": foreign_id
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status(), StatusCode::BAD_REQUEST);

    let bad_req = client
        .post(format!("{base}/api/v1/projects/{project_a}/requirements"))
        .json(&json!({
            "title": "Bad folder",
            "folder_id": foreign_id
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(bad_req.status(), StatusCode::BAD_REQUEST);
}
