//! Datasets / data-driven tests (#237): CRUD, bind, run expansion, execute snapshot.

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
        .json(&json!({ "key": uniq("DS"), "name": name }))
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

async fn login(client: &reqwest::Client, base: &str, email: &str, password: &str) -> String {
    let resp: Value = client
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
    resp["token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn dataset_crud_bind_expand_execute_and_delete_guard() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, _pool) = spawn_app(false).await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base, "Datasets").await;

    let created: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/datasets"))
        .json(&json!({
            "name": "Browsers",
            "description": "Browser matrix",
            "parameters": [{ "name": "browser" }, { "name": "version" }],
            "rows": [
                { "label": "Chrome", "values": { "browser": "Chrome", "version": "120" } },
                { "label": "Firefox", "values": { "browser": "Firefox", "version": "121" } }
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
    let dataset_id = created["id"].as_str().unwrap().to_string();
    assert_eq!(created["name"], "Browsers");
    assert_eq!(created["usage_count"], 0);
    assert_eq!(created["parameters"].as_array().unwrap().len(), 2);
    assert_eq!(created["rows"].as_array().unwrap().len(), 2);
    assert_eq!(created["rows"][0]["values"]["browser"], "Chrome");

    let dup = client
        .post(format!("{base}/api/v1/projects/{project_id}/datasets"))
        .json(&json!({ "name": "Browsers", "parameters": [{ "name": "x" }] }))
        .send()
        .await
        .unwrap();
    assert_eq!(dup.status(), StatusCode::CONFLICT);

    let case: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/cases"))
        .json(&json!({
            "title": "Login on {{browser}}",
            "steps": [{
                "action": "Open {{browser}} {{version}}",
                "expected_result": "{{browser}} shows login",
                "data": "ua={{browser}}"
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
    let case_id = case["case"]["id"].as_str().unwrap().to_string();

    let bound: Value = client
        .put(format!(
            "{base}/api/v1/projects/{project_id}/cases/{case_id}/dataset"
        ))
        .json(&json!({ "dataset_id": dataset_id }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(bound["dataset_id"], dataset_id);
    assert_eq!(bound["dataset_name"], "Browsers");

    let list: Value = client
        .get(format!("{base}/api/v1/projects/{project_id}/datasets"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let row = list
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == dataset_id)
        .unwrap();
    assert_eq!(row["usage_count"], 1);

    let blocked = client
        .delete(format!(
            "{base}/api/v1/projects/{project_id}/datasets/{dataset_id}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(blocked.status(), StatusCode::CONFLICT);

    let plain_case: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/cases"))
        .json(&json!({
            "title": "No dataset",
            "steps": [{ "action": "Plain step" }]
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let plain_id = plain_case["case"]["id"].as_str().unwrap().to_string();

    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&json!({
            "name": "Dataset run",
            "case_ids": [case_id, plain_id],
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
    let items = run["items"].as_array().unwrap();
    // 2 dataset rows + 1 plain case
    assert_eq!(items.len(), 3);
    let dataset_items: Vec<_> = items
        .iter()
        .filter(|i| i["item"]["case_id"] == case_id)
        .collect();
    assert_eq!(dataset_items.len(), 2);
    assert!(dataset_items
        .iter()
        .all(|i| !i["item"]["dataset_row_id"].is_null()));
    let plain_item = items
        .iter()
        .find(|i| i["item"]["case_id"] == plain_id)
        .unwrap();
    assert!(plain_item["item"]["dataset_row_id"].is_null());

    let item_id = dataset_items[0]["item"]["id"].as_str().unwrap().to_string();
    let row_id = dataset_items[0]["item"]["dataset_row_id"]
        .as_str()
        .unwrap()
        .to_string();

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
    let step0 = &exec["steps"][0];
    assert!(
        step0["action"].as_str().unwrap().contains("Chrome")
            || step0["action"].as_str().unwrap().contains("Firefox"),
        "expected interpolated browser in {}",
        step0["action"]
    );
    assert!(!step0["action"].as_str().unwrap().contains("{{browser}}"));

    let result: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/runs/{run_id}/results/execute"
        ))
        .json(&json!({
            "run_item_id": item_id,
            "status": "passed",
            "message": "ok"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(result["result"]["dataset_row_id"], row_id);
    assert!(result["result"]["dataset_values"].is_object());
    let snap = result["result"]["dataset_values"].as_object().unwrap();
    assert!(snap.contains_key("browser"));
    assert!(snap.contains_key("version"));
    let stored_action = result["steps"][0]["action"].as_str().unwrap();
    assert!(!stored_action.contains("{{browser}}"));
    assert!(stored_action.contains("Chrome") || stored_action.contains("Firefox"));

    // Still referenced by run_items / results → 409 even after unbind.
    client
        .delete(format!(
            "{base}/api/v1/projects/{project_id}/cases/{case_id}/dataset"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    let still_used = client
        .delete(format!(
            "{base}/api/v1/projects/{project_id}/datasets/{dataset_id}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(still_used.status(), StatusCode::CONFLICT);

    // Fresh unused dataset can be deleted.
    let unused: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/datasets"))
        .json(&json!({
            "name": "Unused",
            "parameters": [{ "name": "x" }],
            "rows": [{ "values": { "x": "1" } }]
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let unused_id = unused["id"].as_str().unwrap();
    let deleted = client
        .delete(format!(
            "{base}/api/v1/projects/{project_id}/datasets/{unused_id}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn dataset_plan_override_and_non_member_403() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, pool) = spawn_app(true).await;
    let client = reqwest::Client::new();

    let password = format!("Pw-{}", Uuid::new_v4());
    let admin_email = format!("{}@example.com", uniq("adm").to_lowercase());
    let hash = vulyk_api::auth::hash_password(&password).unwrap();
    let admin_id: Uuid = sqlx::query_scalar(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, 'Admin', $2, TRUE) RETURNING id"#,
    )
    .bind(&admin_email)
    .bind(hash)
    .fetch_one(&pool)
    .await
    .unwrap();
    let _ = admin_id;
    let token = login(&client, &base, &admin_email, &password).await;
    let auth =
        |req: reqwest::RequestBuilder| req.header("Authorization", format!("Bearer {token}"));

    let project: Value = auth(
        client
            .post(format!("{base}/api/v1/projects"))
            .json(&json!({ "key": uniq("DP"), "name": "Plan datasets" })),
    )
    .send()
    .await
    .unwrap()
    .error_for_status()
    .unwrap()
    .json()
    .await
    .unwrap();
    let project_id = project["id"].as_str().unwrap().to_string();

    let ds_a: Value = auth(
        client
            .post(format!("{base}/api/v1/projects/{project_id}/datasets"))
            .json(&json!({
                "name": "Case DS",
                "parameters": [{ "name": "env" }],
                "rows": [{ "values": { "env": "case" } }]
            })),
    )
    .send()
    .await
    .unwrap()
    .error_for_status()
    .unwrap()
    .json()
    .await
    .unwrap();
    let ds_b: Value = auth(
        client
            .post(format!("{base}/api/v1/projects/{project_id}/datasets"))
            .json(&json!({
                "name": "Plan DS",
                "parameters": [{ "name": "env" }],
                "rows": [
                    { "values": { "env": "plan-a" } },
                    { "values": { "env": "plan-b" } }
                ]
            })),
    )
    .send()
    .await
    .unwrap()
    .error_for_status()
    .unwrap()
    .json()
    .await
    .unwrap();
    let ds_a_id = ds_a["id"].as_str().unwrap().to_string();
    let ds_b_id = ds_b["id"].as_str().unwrap().to_string();

    let case: Value = auth(
        client
            .post(format!("{base}/api/v1/projects/{project_id}/cases"))
            .json(&json!({
                "title": "Env case",
                "steps": [{ "action": "Use {{env}}" }]
            })),
    )
    .send()
    .await
    .unwrap()
    .error_for_status()
    .unwrap()
    .json()
    .await
    .unwrap();
    let case_id = case["case"]["id"].as_str().unwrap().to_string();

    auth(
        client
            .put(format!(
                "{base}/api/v1/projects/{project_id}/cases/{case_id}/dataset"
            ))
            .json(&json!({ "dataset_id": ds_a_id })),
    )
    .send()
    .await
    .unwrap()
    .error_for_status()
    .unwrap();

    let plan: Value = auth(
        client
            .post(format!("{base}/api/v1/projects/{project_id}/plans"))
            .json(&json!({
                "name": "With override",
                "cases": [{ "case_id": case_id, "dataset_id": ds_b_id }]
            })),
    )
    .send()
    .await
    .unwrap()
    .error_for_status()
    .unwrap()
    .json()
    .await
    .unwrap();
    let plan_id = plan["plan"]["id"].as_str().unwrap().to_string();
    assert_eq!(plan["cases"][0]["dataset_id"], ds_b_id);

    let run: Value = auth(
        client
            .post(format!("{base}/api/v1/projects/{project_id}/runs"))
            .json(&json!({
                "name": "Plan override run",
                "plan_id": plan_id,
                "start": true
            })),
    )
    .send()
    .await
    .unwrap()
    .error_for_status()
    .unwrap()
    .json()
    .await
    .unwrap();
    // Plan override has 2 rows (not case binding's 1).
    assert_eq!(run["items"].as_array().unwrap().len(), 2);

    // Non-member cannot list datasets.
    let outsider_email = format!("{}@example.com", uniq("out").to_lowercase());
    let outsider_pw = format!("Pw-{}", Uuid::new_v4());
    let outsider_hash = vulyk_api::auth::hash_password(&outsider_pw).unwrap();
    sqlx::query(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, 'Outsider', $2, FALSE)"#,
    )
    .bind(&outsider_email)
    .bind(outsider_hash)
    .execute(&pool)
    .await
    .unwrap();
    let outsider_token = login(&client, &base, &outsider_email, &outsider_pw).await;
    let forbidden = client
        .get(format!("{base}/api/v1/projects/{project_id}/datasets"))
        .header("Authorization", format!("Bearer {outsider_token}"))
        .send()
        .await
        .unwrap();
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);
}
