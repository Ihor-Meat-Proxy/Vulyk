//! Admin audit-events list + recording on high-value mutations.

use std::time::Duration;

use serde_json::Value;
use vulyk_api::auth::hash_password;
use vulyk_api::services::audit;

async fn spawn_app() -> (String, sqlx::PgPool) {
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
            required: true,
            jwt_secret: "test-secret-audit".into(),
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

fn unique_email(prefix: &str) -> String {
    format!("{prefix}+{}@example.com", uuid::Uuid::new_v4().simple())
}

/// Unique per call so CodeQL does not flag a hard-coded credential.
fn test_password() -> String {
    format!("aud-{}", uuid::Uuid::new_v4())
}

async fn insert_admin(pool: &sqlx::PgPool, email: &str, password: &str) -> uuid::Uuid {
    let hash = hash_password(password).expect("hash");
    sqlx::query_scalar(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, $2, $3, TRUE)
           RETURNING id"#,
    )
    .bind(email)
    .bind("Audit Admin")
    .bind(hash)
    .fetch_one(pool)
    .await
    .expect("insert admin")
}

async fn insert_user(pool: &sqlx::PgPool, email: &str, password: &str) -> uuid::Uuid {
    let hash = hash_password(password).expect("hash");
    sqlx::query_scalar(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, $2, $3, FALSE)
           RETURNING id"#,
    )
    .bind(email)
    .bind("Regular User")
    .bind(hash)
    .fetch_one(pool)
    .await
    .expect("insert user")
}

async fn login(client: &reqwest::Client, base: &str, email: &str, password: &str) -> String {
    let login: Value = client
        .post(format!("{base}/api/v1/auth/login"))
        .json(&serde_json::json!({
            "email": email,
            "password": password
        }))
        .send()
        .await
        .expect("login")
        .error_for_status()
        .expect("login ok")
        .json()
        .await
        .expect("login json");
    login["token"].as_str().expect("token").to_string()
}

#[tokio::test]
async fn audit_events_list_requires_admin_and_filters() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }

    let (base, pool) = spawn_app().await;
    let client = reqwest::Client::new();

    let admin_email = unique_email("audit-admin");
    let user_email = unique_email("audit-user");
    let password = test_password();
    let admin_id = insert_admin(&pool, &admin_email, &password).await;
    insert_user(&pool, &user_email, &password).await;
    let admin_token = login(&client, &base, &admin_email, &password).await;
    let user_token = login(&client, &base, &user_email, &password).await;

    let marker = uuid::Uuid::new_v4().to_string();
    audit::record_audit_resource(
        &pool,
        Some(admin_id),
        "instance.rollback",
        "update_job",
        &marker,
        serde_json::json!({ "target_version": "0.0.0-test", "confirm": "ROLLBACK" }),
    )
    .await
    .expect("seed rollback audit");
    audit::record_audit_resource(
        &pool,
        Some(admin_id),
        "user.create",
        "user",
        &uuid::Uuid::new_v4().to_string(),
        serde_json::json!({ "email": "seeded@example.com" }),
    )
    .await
    .expect("seed user.create audit");

    let anon = client
        .get(format!("{base}/api/v1/admin/audit-events"))
        .send()
        .await
        .expect("anon");
    assert!(
        anon.status().is_client_error(),
        "anonymous must not list audit events"
    );

    let forbidden = client
        .get(format!("{base}/api/v1/admin/audit-events"))
        .bearer_auth(&user_token)
        .send()
        .await
        .expect("non-admin");
    assert_eq!(
        forbidden.status().as_u16(),
        403,
        "non-admin must get 403: {}",
        forbidden.text().await.unwrap_or_default()
    );

    let listed = client
        .get(format!("{base}/api/v1/admin/audit-events"))
        .bearer_auth(&admin_token)
        .query(&[("limit", "50")])
        .send()
        .await
        .expect("list");
    assert!(
        listed.status().is_success(),
        "{}",
        listed.text().await.unwrap_or_default()
    );
    let body: Value = listed.json().await.expect("list json");
    assert!(body["total"].as_i64().unwrap_or(0) >= 2);
    assert!(body["items"]
        .as_array()
        .map(|a| !a.is_empty())
        .unwrap_or(false));

    let filtered = client
        .get(format!("{base}/api/v1/admin/audit-events"))
        .bearer_auth(&admin_token)
        .query(&[
            ("action", "instance.rollback"),
            ("resource_id", marker.as_str()),
            ("actor_user_id", &admin_id.to_string()),
        ])
        .send()
        .await
        .expect("filter");
    assert!(
        filtered.status().is_success(),
        "{}",
        filtered.text().await.unwrap_or_default()
    );
    let filtered_body: Value = filtered.json().await.expect("filter json");
    assert_eq!(filtered_body["total"], 1);
    let items = filtered_body["items"].as_array().expect("items");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["action"], "instance.rollback");
    assert_eq!(items[0]["resource_id"], marker);
    assert_eq!(items[0]["actor_user_id"], admin_id.to_string());
}

#[tokio::test]
async fn user_create_and_settings_update_write_audit_events() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }

    let (base, pool) = spawn_app().await;
    let client = reqwest::Client::new();

    let admin_email = unique_email("audit-mut");
    let password = test_password();
    let admin_id = insert_admin(&pool, &admin_email, &password).await;
    let admin_token = login(&client, &base, &admin_email, &password).await;

    let new_email = unique_email("created");
    let new_password = test_password();
    let created = client
        .post(format!("{base}/api/v1/users"))
        .bearer_auth(&admin_token)
        .json(&serde_json::json!({
            "email": new_email,
            "display_name": "Created User",
            "password": new_password,
            "is_system_admin": false
        }))
        .send()
        .await
        .expect("create user");
    assert!(
        created.status().is_success(),
        "{}",
        created.text().await.unwrap_or_default()
    );
    let created_body: Value = created.json().await.expect("created json");
    let created_id = created_body["id"].as_str().expect("id");

    let settings = client
        .put(format!("{base}/api/v1/admin/settings"))
        .bearer_auth(&admin_token)
        .json(&serde_json::json!({
            "instance_name": format!("Audit Instance {}", uuid::Uuid::new_v4().simple())
        }))
        .send()
        .await
        .expect("settings");
    assert!(
        settings.status().is_success(),
        "{}",
        settings.text().await.unwrap_or_default()
    );

    let user_events: Value = client
        .get(format!("{base}/api/v1/admin/audit-events"))
        .bearer_auth(&admin_token)
        .query(&[
            ("action", "user.create"),
            ("resource_id", created_id),
            ("actor_user_id", &admin_id.to_string()),
        ])
        .send()
        .await
        .expect("user.create list")
        .error_for_status()
        .expect("user.create ok")
        .json()
        .await
        .expect("user.create json");
    assert_eq!(user_events["total"], 1);
    assert_eq!(user_events["items"][0]["resource_type"], "user");
    assert_eq!(user_events["items"][0]["details"]["email"], new_email);

    let settings_events: Value = client
        .get(format!("{base}/api/v1/admin/audit-events"))
        .bearer_auth(&admin_token)
        .query(&[
            ("action", "settings.update"),
            ("actor_user_id", &admin_id.to_string()),
            ("limit", "5"),
        ])
        .send()
        .await
        .expect("settings list")
        .error_for_status()
        .expect("settings ok")
        .json()
        .await
        .expect("settings json");
    assert!(settings_events["total"].as_i64().unwrap_or(0) >= 1);
    assert_eq!(
        settings_events["items"][0]["details"]["fields"]["instance_name"],
        true
    );
}
