//! Defects API (#242): list/get/link/update + create-from-failure enrichment.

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

async fn create_project(client: &reqwest::Client, base: &str) -> String {
    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&json!({ "key": uniq("DF"), "name": "Defects" }))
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
async fn defects_link_list_get_update_and_create_from_result() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, _pool) = spawn_app(false).await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base).await;

    let case: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/cases"))
        .json(&json!({
            "title": "Login fails",
            "steps": [{ "action": "Open login", "expected_result": "Form", "data": "" }]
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
    let case_key = case["case"]["key"].as_str().unwrap().to_string();

    let linked: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/defects:link"))
        .json(&json!({
            "title": "Manual linked bug",
            "external_key": "BUG-1",
            "external_url": "https://example.test/BUG-1",
            "case_id": case_id
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(linked["external_key"], "BUG-1");
    assert_eq!(linked["case_key"], case_key);
    let defect_id = linked["id"].as_str().unwrap().to_string();

    let listed: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/defects?status=open&q=BUG"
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

    let got: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/defects/{defect_id}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(got["title"], "Manual linked bug");

    let updated: Value = client
        .put(format!(
            "{base}/api/v1/projects/{project_id}/defects/{defect_id}"
        ))
        .json(&json!({ "status": "closed" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(updated["status"], "closed");

    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&json!({
            "name": "Fail run",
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

    let executed: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/runs/{run_id}/results/execute"
        ))
        .json(&json!({
            "run_item_id": item_id,
            "status": "failed",
            "message": "Null pointer in auth"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let result_id = executed["result"]["id"]
        .as_str()
        .or_else(|| executed["id"].as_str())
        .expect("result id")
        .to_string();

    let integration: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/integrations"))
        .json(&json!({
            "kind": "openproject",
            "name": "OP fixture",
            "base_url": "https://openproject.example",
            "config": {
                "project_id": 1,
                "fixture_defect": { "id": 99, "subject": "From failure" }
            },
            "secrets": { "api_token": "fixture-not-real" }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();

    let created: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/defects"))
        .json(&json!({
            "integration_id": integration["id"],
            "result_id": result_id,
            "title": "Auth NPE"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(created["external_key"], "WP-99");
    assert_eq!(created["case_id"], case_id);
    assert_eq!(created["result_id"], result_id);

    let bad = client
        .post(format!("{base}/api/v1/projects/{project_id}/defects"))
        .json(&json!({
            "integration_id": integration["id"],
            "result_id": Uuid::new_v4(),
            "title": "Missing result"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn github_issues_create_dual_writes_external_links() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, pool) = spawn_app(false).await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base).await;

    let integration: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/integrations"))
        .json(&json!({
            "kind": "github_issues",
            "name": "GH fixture",
            "base_url": "",
            "config": {
                "owner": "acme",
                "repo": "app",
                "fixture_defect": {
                    "number": 7,
                    "html_url": "https://github.com/acme/app/issues/7"
                }
            },
            "secrets": { "token": "fixture-not-real" }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(integration["kind"], "github_issues");

    let created: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/defects"))
        .json(&json!({
            "integration_id": integration["id"],
            "title": "GitHub filed bug"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(created["external_key"], "#7");
    assert_eq!(
        created["external_url"],
        "https://github.com/acme/app/issues/7"
    );
    let defect_id = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();
    let project_uuid = Uuid::parse_str(&project_id).unwrap();

    let link_count: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint FROM external_links
           WHERE project_id = $1 AND entity_type = 'defect' AND entity_id = $2
             AND external_key = '#7'"#,
    )
    .bind(project_uuid)
    .bind(defect_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(link_count, 1);

    let linked: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/defects:link"))
        .json(&json!({
            "integration_id": integration["id"],
            "title": "Existing GH issue",
            "external_key": "#99",
            "external_url": "https://github.com/acme/app/issues/99"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let linked_id = Uuid::parse_str(linked["id"].as_str().unwrap()).unwrap();
    let linked_count: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint FROM external_links
           WHERE project_id = $1 AND entity_type = 'defect' AND entity_id = $2"#,
    )
    .bind(project_uuid)
    .bind(linked_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(linked_count, 1);
}

#[tokio::test]
async fn remaining_tracker_kinds_create_via_fixture() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, _pool) = spawn_app(false).await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base).await;

    let cases = [
        (
            "gitlab_issues",
            json!({
                "project_id": "acme/app",
                "fixture_defect": {
                    "iid": 3,
                    "web_url": "https://gitlab.com/acme/app/-/issues/3"
                }
            }),
            "#3",
        ),
        (
            "linear",
            json!({
                "team_id": "team-1",
                "fixture_defect": {
                    "id": "iss-1",
                    "identifier": "ENG-9",
                    "url": "https://linear.app/acme/issue/ENG-9"
                }
            }),
            "ENG-9",
        ),
        (
            "azure_boards",
            json!({
                "organization": "acme",
                "project": "app",
                "fixture_defect": { "id": 55 }
            }),
            "AB-55",
        ),
    ];

    for (kind, config, expected_key) in cases {
        let integration: Value = client
            .post(format!("{base}/api/v1/projects/{project_id}/integrations"))
            .json(&json!({
                "kind": kind,
                "name": format!("{kind} fixture"),
                "base_url": "",
                "config": config,
                "secrets": { "token": "fixture-not-real", "api_key": "fixture", "pat": "fixture" }
            }))
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(integration["kind"], kind);

        let created: Value = client
            .post(format!("{base}/api/v1/projects/{project_id}/defects"))
            .json(&json!({
                "integration_id": integration["id"],
                "title": format!("{kind} bug")
            }))
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(created["external_key"], expected_key);
    }
}
