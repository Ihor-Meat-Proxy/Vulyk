//! Configurations / matrix runs (#238): CRUD, CreateRun expansion, execute snapshot.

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

fn test_password() -> String {
    format!("Pw-{}", Uuid::new_v4())
}

async fn create_project(client: &reqwest::Client, base: &str, name: &str) -> String {
    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&json!({ "key": uniq("CF"), "name": name }))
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
        .json(&json!({
            "title": title,
            "steps": [{
                "action": "Open {{browser}} on {{os}} user={{user}}",
                "expected_result": "{{browser}} ready",
                "data": "env={{env}}"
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
    case["case"]["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn configuration_crud_matrix_execute_delete_guard_and_cap() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, _pool) = spawn_app(false).await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base, "Configs").await;

    let browsers: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/configuration-groups"
        ))
        .json(&json!({ "name": "Browser", "description": "Browsers", "position": 0 }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let browser_gid = browsers["id"].as_str().unwrap().to_string();
    assert_eq!(browsers["name"], "Browser");
    assert!(browsers["configurations"].as_array().unwrap().is_empty());

    let dup_group = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/configuration-groups"
        ))
        .json(&json!({ "name": "Browser" }))
        .send()
        .await
        .unwrap();
    assert_eq!(dup_group.status(), StatusCode::CONFLICT);

    let os_group: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/configuration-groups"
        ))
        .json(&json!({ "name": "OS", "position": 1 }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let os_gid = os_group["id"].as_str().unwrap().to_string();

    let chrome: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/configuration-groups/{browser_gid}/configurations"
        ))
        .json(&json!({
            "name": "Chrome",
            "variables": { "browser": "Chrome", "env": "from-browser" }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let chrome_id = chrome["id"].as_str().unwrap().to_string();
    assert_eq!(chrome["variables"]["browser"], "Chrome");

    let firefox: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/configuration-groups/{browser_gid}/configurations"
        ))
        .json(&json!({
            "name": "Firefox",
            "variables": { "browser": "Firefox", "env": "from-browser" }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let firefox_id = firefox["id"].as_str().unwrap().to_string();

    let windows: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/configuration-groups/{os_gid}/configurations"
        ))
        .json(&json!({
            "name": "Windows",
            "variables": { "os": "Windows", "env": "from-os" }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let windows_id = windows["id"].as_str().unwrap().to_string();

    let linux: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/configuration-groups/{os_gid}/configurations"
        ))
        .json(&json!({
            "name": "Linux",
            "variables": { "os": "Linux", "env": "from-os" }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let linux_id = linux["id"].as_str().unwrap().to_string();

    let case_id = create_case(
        &client,
        &base,
        &project_id,
        "Matrix case {{browser}} {{os}}",
    )
    .await;

    // Empty configuration_ids → backward compatible single item.
    let plain_run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&json!({
            "name": "No matrix",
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
    assert_eq!(plain_run["items"].as_array().unwrap().len(), 1);
    assert!(plain_run["items"][0]["item"]["configuration_id"].is_null());

    // 2 groups × 2 configs → 4 combos × 1 case.
    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&json!({
            "name": "Matrix run",
            "case_ids": [case_id],
            "configuration_ids": [chrome_id, firefox_id, windows_id, linux_id],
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
    assert_eq!(items.len(), 4);
    assert!(items
        .iter()
        .all(|i| !i["item"]["configuration_id"].is_null()));

    let run_configs: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/runs/{run_id}/configurations"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(run_configs.as_array().unwrap().len(), 4);
    let labels: Vec<&str> = run_configs
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["label"].as_str().unwrap())
        .collect();
    assert!(labels
        .iter()
        .any(|l| l.contains("Chrome") && l.contains("Windows")));

    let item_id = items[0]["item"]["id"].as_str().unwrap().to_string();
    let cfg_id = items[0]["item"]["configuration_id"]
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
    let action = exec["steps"][0]["action"].as_str().unwrap();
    assert!(!action.contains("{{browser}}"));
    assert!(!action.contains("{{os}}"));
    // Later group (OS) overrides env; dataset absent so user stays unfilled.
    assert!(action.contains("user={{user}}") || action.contains("user="));
    let env_data = exec["steps"][0]["data"].as_str().unwrap();
    assert!(
        env_data.contains("from-os"),
        "later group should override env: {env_data}"
    );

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
    assert_eq!(result["result"]["configuration_id"], cfg_id);
    assert!(result["result"]["configuration_values"].is_object());
    let snap = result["result"]["configuration_values"]
        .as_object()
        .unwrap();
    assert!(snap.contains_key("browser"));
    assert!(snap.contains_key("os"));
    assert_eq!(snap.get("env").and_then(|v| v.as_str()), Some("from-os"));

    let filtered: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/runs/{run_id}/results?configuration_id={cfg_id}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(filtered["total"], 1);
    assert_eq!(filtered["items"][0]["configuration_id"], cfg_id);

    // Delete in-use configuration / group → 409.
    let blocked_cfg = client
        .delete(format!(
            "{base}/api/v1/projects/{project_id}/configuration-groups/{browser_gid}/configurations/{chrome_id}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(blocked_cfg.status(), StatusCode::CONFLICT);

    let blocked_group = client
        .delete(format!(
            "{base}/api/v1/projects/{project_id}/configuration-groups/{browser_gid}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(blocked_group.status(), StatusCode::CONFLICT);

    // Unused group can be deleted.
    let unused: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/configuration-groups"
        ))
        .json(&json!({ "name": "Unused" }))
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
            "{base}/api/v1/projects/{project_id}/configuration-groups/{unused_id}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);

    // Oversized matrix → 400 (bulk-seed via SQL to keep the test fast).
    let (base2, pool) = spawn_app(false).await;
    let client2 = reqwest::Client::new();
    let project2 = create_project(&client2, &base2, "Cap").await;
    let project2_uuid = Uuid::parse_str(&project2).unwrap();
    let group_id: Uuid = sqlx::query_scalar(
        r#"INSERT INTO configuration_groups (project_id, name, position)
           VALUES ($1, 'Bloated', 0) RETURNING id"#,
    )
    .bind(project2_uuid)
    .fetch_one(&pool)
    .await
    .unwrap();
    let mut bloated_ids = Vec::with_capacity(100);
    for i in 0..100 {
        let id: Uuid = sqlx::query_scalar(
            r#"INSERT INTO configurations (group_id, name, position)
               VALUES ($1, $2, $3) RETURNING id"#,
        )
        .bind(group_id)
        .bind(format!("C{i}"))
        .bind(i)
        .fetch_one(&pool)
        .await
        .unwrap();
        bloated_ids.push(id.to_string());
    }
    let mut many_cases = Vec::with_capacity(51);
    for i in 0..51 {
        many_cases.push(create_case(&client2, &base2, &project2, &format!("Cap {i}")).await);
    }
    // 51 cases × 100 configs = 5100 > 5000.
    let oversized = client2
        .post(format!("{base2}/api/v1/projects/{project2}/runs"))
        .json(&json!({
            "name": "Too big",
            "case_ids": many_cases,
            "configuration_ids": bloated_ids,
            "start": true
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(oversized.status(), StatusCode::BAD_REQUEST);
    let body: Value = oversized.json().await.unwrap();
    let msg = body
        .pointer("/error/message")
        .and_then(|v| v.as_str())
        .or_else(|| body.get("message").and_then(|v| v.as_str()))
        .unwrap_or_default();
    assert!(
        msg.contains("5000") || msg.contains("run items"),
        "unexpected message: {body}"
    );
}

#[tokio::test]
async fn configuration_coexists_with_dataset_rows_and_dataset_overrides() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, _pool) = spawn_app(false).await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base, "Config×Dataset").await;

    let group: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/configuration-groups"
        ))
        .json(&json!({ "name": "Env" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let gid = group["id"].as_str().unwrap().to_string();
    let staging: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/configuration-groups/{gid}/configurations"
        ))
        .json(&json!({
            "name": "Staging",
            "variables": { "env": "staging", "user": "cfg-user" }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let prod: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/configuration-groups/{gid}/configurations"
        ))
        .json(&json!({
            "name": "Prod",
            "variables": { "env": "prod", "user": "cfg-user" }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let staging_id = staging["id"].as_str().unwrap().to_string();
    let prod_id = prod["id"].as_str().unwrap().to_string();

    let dataset: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/datasets"))
        .json(&json!({
            "name": "Users",
            "parameters": [{ "name": "user" }, { "name": "browser" }],
            "rows": [
                { "label": "Alice", "values": { "user": "alice", "browser": "Chrome" } },
                { "label": "Bob", "values": { "user": "bob", "browser": "Firefox" } }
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
    let dataset_id = dataset["id"].as_str().unwrap().to_string();

    let case_id = create_case(&client, &base, &project_id, "Data×Config").await;
    client
        .put(format!(
            "{base}/api/v1/projects/{project_id}/cases/{case_id}/dataset"
        ))
        .json(&json!({ "dataset_id": dataset_id }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    // 2 dataset rows × 2 configs = 4 items.
    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&json!({
            "name": "Combined",
            "case_ids": [case_id],
            "configuration_ids": [staging_id, prod_id],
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
    let items = run["items"].as_array().unwrap();
    assert_eq!(items.len(), 4);
    assert!(items.iter().all(
        |i| !i["item"]["dataset_row_id"].is_null() && !i["item"]["configuration_id"].is_null()
    ));

    let item_id = items[0]["item"]["id"].as_str().unwrap().to_string();
    let exec: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/runs/{}/items/{item_id}",
            run["run"]["id"].as_str().unwrap()
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let action = exec["steps"][0]["action"].as_str().unwrap();
    // Dataset overrides config `user`.
    assert!(
        action.contains("user=alice") || action.contains("user=bob"),
        "dataset should override config user: {action}"
    );
    assert!(
        !action.contains("cfg-user"),
        "config user should lose to dataset: {action}"
    );
}

#[tokio::test]
async fn configuration_non_member_403() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, pool) = spawn_app(true).await;
    let client = reqwest::Client::new();

    let password = test_password();
    let admin_email = format!("{}@example.com", uniq("adm").to_lowercase());
    let hash = vulyk_api::auth::hash_password(&password).unwrap();
    sqlx::query(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, 'Admin', $2, TRUE)"#,
    )
    .bind(&admin_email)
    .bind(hash)
    .execute(&pool)
    .await
    .unwrap();

    let login: Value = client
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
    let token = login["token"].as_str().unwrap();
    let auth =
        |req: reqwest::RequestBuilder| req.header("Authorization", format!("Bearer {token}"));

    let project: Value = auth(
        client
            .post(format!("{base}/api/v1/projects"))
            .json(&json!({ "key": uniq("CG"), "name": "Auth configs" })),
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

    auth(
        client
            .post(format!(
                "{base}/api/v1/projects/{project_id}/configuration-groups"
            ))
            .json(&json!({ "name": "Browser" })),
    )
    .send()
    .await
    .unwrap()
    .error_for_status()
    .unwrap();

    let outsider_email = format!("{}@example.com", uniq("out").to_lowercase());
    let outsider_pw = test_password();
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
    let outsider_login: Value = client
        .post(format!("{base}/api/v1/auth/login"))
        .json(&json!({ "email": outsider_email, "password": outsider_pw }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let outsider_token = outsider_login["token"].as_str().unwrap();
    let forbidden = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/configuration-groups"
        ))
        .header("Authorization", format!("Bearer {outsider_token}"))
        .send()
        .await
        .unwrap();
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);
}
