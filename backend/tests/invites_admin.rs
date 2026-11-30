//! Admin invite create / list / revoke + register with token.

use std::time::Duration;

use serde_json::Value;
use vulyk_api::auth::hash_password;
use vulyk_api::settings::{self, RegistrationMode};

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
            jwt_secret: "test-secret-invites".into(),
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
    format!("inv-{}", uuid::Uuid::new_v4())
}

async fn insert_admin(pool: &sqlx::PgPool, email: &str, password: &str) -> uuid::Uuid {
    let hash = hash_password(password).expect("hash");
    sqlx::query_scalar(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, $2, $3, TRUE)
           RETURNING id"#,
    )
    .bind(email)
    .bind("Invite Admin")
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
async fn admin_can_create_list_revoke_invite_and_register_with_token() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }

    let (base, pool) = spawn_app(true).await;
    let client = reqwest::Client::new();

    let admin_email = unique_email("inv-admin");
    let admin_password = test_password();
    insert_admin(&pool, &admin_email, &admin_password).await;
    let admin_token = login(&client, &base, &admin_email, &admin_password).await;

    // Enable invite registration mode (setup must be complete for register).
    let mut settings = settings::load_settings(&pool).await.expect("load settings");
    settings.setup_completed = true;
    settings.registration_mode = RegistrationMode::Invite;
    settings::save_settings(&pool, &settings)
        .await
        .expect("save settings");

    let invitee = unique_email("invitee");
    let create: Value = client
        .post(format!("{base}/api/v1/admin/invites"))
        .bearer_auth(&admin_token)
        .json(&serde_json::json!({
            "email": invitee,
            "role": "developer",
            "expires_in_days": 3
        }))
        .send()
        .await
        .expect("create")
        .error_for_status()
        .expect("create ok")
        .json()
        .await
        .expect("create json");

    let invite_id = create["invite"]["id"].as_str().expect("id");
    let invite_token = create["token"].as_str().expect("token");
    assert!(invite_token.starts_with("vulyk_inv_"));
    assert_eq!(create["invite"]["email"].as_str(), Some(invitee.as_str()));
    assert_eq!(create["invite"]["role"].as_str(), Some("developer"));
    assert!(create["invite"]["accepted_at"].is_null());

    let pending: Value = client
        .get(format!("{base}/api/v1/admin/invites"))
        .bearer_auth(&admin_token)
        .send()
        .await
        .expect("list")
        .error_for_status()
        .expect("list ok")
        .json()
        .await
        .expect("list json");
    let pending_arr = pending.as_array().expect("array");
    assert!(pending_arr
        .iter()
        .any(|row| row["id"].as_str() == Some(invite_id)));

    // Register with invite token.
    let password = test_password();
    let register_res = client
        .post(format!("{base}/api/v1/auth/register"))
        .json(&serde_json::json!({
            "email": invitee,
            "password": password,
            "display_name": "Invitee",
            "invite_token": invite_token
        }))
        .send()
        .await
        .expect("register");
    let register_status = register_res.status();
    let register_body = register_res.text().await.expect("body");
    assert!(
        register_status.is_success(),
        "register failed {register_status}: {register_body}"
    );
    let register: Value = serde_json::from_str(&register_body).expect("register json");
    assert!(register["token"].as_str().is_some());

    let accepted: Value = client
        .get(format!("{base}/api/v1/admin/invites?status=accepted"))
        .bearer_auth(&admin_token)
        .send()
        .await
        .expect("list accepted")
        .error_for_status()
        .expect("list accepted ok")
        .json()
        .await
        .expect("list accepted json");
    assert!(accepted
        .as_array()
        .expect("array")
        .iter()
        .any(|row| row["id"].as_str() == Some(invite_id) && row["accepted_at"].is_string()));

    // Create another invite and revoke it.
    let other = unique_email("revoke-me");
    let create2: Value = client
        .post(format!("{base}/api/v1/admin/invites"))
        .bearer_auth(&admin_token)
        .json(&serde_json::json!({ "email": other }))
        .send()
        .await
        .expect("create2")
        .error_for_status()
        .expect("create2 ok")
        .json()
        .await
        .expect("create2 json");
    let revoke_id = create2["invite"]["id"].as_str().expect("id2");
    let revoke_token = create2["token"].as_str().expect("token2").to_string();

    let revoke = client
        .delete(format!("{base}/api/v1/admin/invites/{revoke_id}"))
        .bearer_auth(&admin_token)
        .send()
        .await
        .expect("revoke");
    assert_eq!(revoke.status(), reqwest::StatusCode::NO_CONTENT);

    // Revoked token cannot register.
    let denied = client
        .post(format!("{base}/api/v1/auth/register"))
        .json(&serde_json::json!({
            "email": other,
            "password": password,
            "display_name": "Nope",
            "invite_token": revoke_token
        }))
        .send()
        .await
        .expect("register revoked");
    assert_eq!(denied.status(), reqwest::StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn non_admin_cannot_manage_invites() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }

    let (base, pool) = spawn_app(true).await;
    let client = reqwest::Client::new();

    let user_email = unique_email("inv-user");
    let user_password = test_password();
    insert_user(&pool, &user_email, &user_password).await;
    let user_token = login(&client, &base, &user_email, &user_password).await;

    let list = client
        .get(format!("{base}/api/v1/admin/invites"))
        .bearer_auth(&user_token)
        .send()
        .await
        .expect("list");
    assert_eq!(list.status(), reqwest::StatusCode::FORBIDDEN);

    let create = client
        .post(format!("{base}/api/v1/admin/invites"))
        .bearer_auth(&user_token)
        .json(&serde_json::json!({ "email": unique_email("x") }))
        .send()
        .await
        .expect("create");
    assert_eq!(create.status(), reqwest::StatusCode::FORBIDDEN);
}
