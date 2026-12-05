//! Optional TOTP MFA: enroll → login challenge → verify.

use std::time::Duration;

use serde_json::Value;
use vulyk_api::auth::{hash_password, totp};

async fn spawn_app() -> (String, sqlx::PgPool) {
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set for integration tests");
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect db");
    vulyk_api::db::migrate(&pool).await.expect("migrate");

    let state = vulyk_api::routes::AppState {
        pool: pool.clone(),
        secrets: vulyk_api::crypto::SecretsKey::parse("test-secrets-key-mfa"),
        auth: vulyk_api::auth::AuthConfig {
            required: true,
            jwt_secret: "test-secret-mfa-totp".into(),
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

fn test_password() -> String {
    format!("mfa-{}", uuid::Uuid::new_v4())
}

async fn insert_user(pool: &sqlx::PgPool, email: &str, password: &str) -> uuid::Uuid {
    let hash = hash_password(password).expect("hash");
    sqlx::query_scalar(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, $2, $3, FALSE)
           RETURNING id"#,
    )
    .bind(email)
    .bind("MFA User")
    .bind(hash)
    .fetch_one(pool)
    .await
    .expect("insert user")
}

async fn login_token(client: &reqwest::Client, base: &str, email: &str, password: &str) -> String {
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
async fn totp_enroll_then_login_requires_mfa_and_verify() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skip: DATABASE_URL unset");
        return;
    }
    let (base, pool) = spawn_app().await;
    let client = reqwest::Client::new();
    let email = unique_email("mfa");
    let password = test_password();
    insert_user(&pool, &email, &password).await;

    let token = login_token(&client, &base, &email, &password).await;

    let setup: Value = client
        .post(format!("{base}/api/v1/auth/mfa/totp/setup"))
        .bearer_auth(&token)
        .send()
        .await
        .expect("setup")
        .error_for_status()
        .expect("setup ok")
        .json()
        .await
        .expect("setup json");
    let secret_b32 = setup["secret"].as_str().expect("secret");
    let secret = totp::secret_from_base32(secret_b32).expect("decode secret");
    let now = chrono::Utc::now().timestamp() as u64;
    let code = totp::code_at(&secret, now).expect("code");

    let confirm: Value = client
        .post(format!("{base}/api/v1/auth/mfa/totp/confirm"))
        .bearer_auth(&token)
        .json(&serde_json::json!({ "code": code }))
        .send()
        .await
        .expect("confirm")
        .error_for_status()
        .expect("confirm ok")
        .json()
        .await
        .expect("confirm json");
    assert!(
        confirm["recovery_codes"]
            .as_array()
            .map(|a| a.len())
            .unwrap_or(0)
            >= 1
    );

    let challenge_resp = client
        .post(format!("{base}/api/v1/auth/login"))
        .json(&serde_json::json!({
            "email": email,
            "password": password
        }))
        .send()
        .await
        .expect("login mfa");
    assert_eq!(challenge_resp.status(), reqwest::StatusCode::ACCEPTED);
    let challenge: Value = challenge_resp.json().await.expect("challenge json");
    assert_eq!(challenge["mfa_required"], true);
    let mfa_token = challenge["mfa_token"].as_str().expect("mfa_token");

    let now2 = chrono::Utc::now().timestamp() as u64;
    let code2 = totp::code_at(&secret, now2).expect("code2");
    let verified: Value = client
        .post(format!("{base}/api/v1/auth/mfa/verify"))
        .json(&serde_json::json!({
            "mfa_token": mfa_token,
            "code": code2
        }))
        .send()
        .await
        .expect("verify")
        .error_for_status()
        .expect("verify ok")
        .json()
        .await
        .expect("verify json");
    assert!(verified["token"].as_str().is_some());
}

#[tokio::test]
async fn recovery_code_completes_mfa_challenge() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skip: DATABASE_URL unset");
        return;
    }
    let (base, pool) = spawn_app().await;
    let client = reqwest::Client::new();
    let email = unique_email("mfa-recovery");
    let password = test_password();
    insert_user(&pool, &email, &password).await;

    let token = login_token(&client, &base, &email, &password).await;
    let setup: Value = client
        .post(format!("{base}/api/v1/auth/mfa/totp/setup"))
        .bearer_auth(&token)
        .send()
        .await
        .expect("setup")
        .error_for_status()
        .expect("setup ok")
        .json()
        .await
        .expect("setup json");
    let secret =
        totp::secret_from_base32(setup["secret"].as_str().expect("secret")).expect("decode secret");
    let code = totp::code_at(&secret, chrono::Utc::now().timestamp() as u64).expect("code");
    let confirm: Value = client
        .post(format!("{base}/api/v1/auth/mfa/totp/confirm"))
        .bearer_auth(&token)
        .json(&serde_json::json!({ "code": code }))
        .send()
        .await
        .expect("confirm")
        .error_for_status()
        .expect("confirm ok")
        .json()
        .await
        .expect("confirm json");
    let recovery = confirm["recovery_codes"][0]
        .as_str()
        .expect("recovery code")
        .to_string();

    let challenge: Value = client
        .post(format!("{base}/api/v1/auth/login"))
        .json(&serde_json::json!({ "email": email, "password": password }))
        .send()
        .await
        .expect("login mfa")
        .json()
        .await
        .expect("challenge json");
    let mfa_token = challenge["mfa_token"].as_str().expect("mfa_token");

    let verified: Value = client
        .post(format!("{base}/api/v1/auth/mfa/verify"))
        .json(&serde_json::json!({
            "mfa_token": mfa_token,
            "code": recovery
        }))
        .send()
        .await
        .expect("verify recovery")
        .error_for_status()
        .expect("verify recovery ok")
        .json()
        .await
        .expect("verify json");
    assert!(verified["token"].as_str().is_some());
}

#[tokio::test]
async fn regenerate_recovery_codes_invalidates_old() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skip: DATABASE_URL unset");
        return;
    }
    let (base, pool) = spawn_app().await;
    let client = reqwest::Client::new();
    let email = unique_email("mfa-regen");
    let password = test_password();
    insert_user(&pool, &email, &password).await;

    let token = login_token(&client, &base, &email, &password).await;
    let setup: Value = client
        .post(format!("{base}/api/v1/auth/mfa/totp/setup"))
        .bearer_auth(&token)
        .send()
        .await
        .expect("setup")
        .error_for_status()
        .expect("setup ok")
        .json()
        .await
        .expect("setup json");
    let secret =
        totp::secret_from_base32(setup["secret"].as_str().expect("secret")).expect("decode secret");
    let code = totp::code_at(&secret, chrono::Utc::now().timestamp() as u64).expect("code");
    let confirm: Value = client
        .post(format!("{base}/api/v1/auth/mfa/totp/confirm"))
        .bearer_auth(&token)
        .json(&serde_json::json!({ "code": code }))
        .send()
        .await
        .expect("confirm")
        .error_for_status()
        .expect("confirm ok")
        .json()
        .await
        .expect("confirm json");
    let old_recovery = confirm["recovery_codes"][0]
        .as_str()
        .expect("recovery code")
        .to_string();

    let code2 = totp::code_at(&secret, chrono::Utc::now().timestamp() as u64).expect("code2");
    let regen: Value = client
        .post(format!("{base}/api/v1/auth/mfa/totp/recovery/regenerate"))
        .bearer_auth(&token)
        .json(&serde_json::json!({
            "password": password,
            "code": code2
        }))
        .send()
        .await
        .expect("regen")
        .error_for_status()
        .expect("regen ok")
        .json()
        .await
        .expect("regen json");
    let new_codes = regen["recovery_codes"].as_array().expect("new codes");
    assert!(!new_codes.is_empty());
    assert!(
        !new_codes
            .iter()
            .any(|c| c.as_str() == Some(old_recovery.as_str())),
        "regenerated set should not reuse prior plaintext codes"
    );

    let challenge: Value = client
        .post(format!("{base}/api/v1/auth/login"))
        .json(&serde_json::json!({ "email": email, "password": password }))
        .send()
        .await
        .expect("login mfa")
        .json()
        .await
        .expect("challenge json");
    let mfa_token = challenge["mfa_token"].as_str().expect("mfa_token");
    let stale = client
        .post(format!("{base}/api/v1/auth/mfa/verify"))
        .json(&serde_json::json!({
            "mfa_token": mfa_token,
            "code": old_recovery
        }))
        .send()
        .await
        .expect("verify stale");
    assert_eq!(stale.status(), reqwest::StatusCode::UNAUTHORIZED);

    let challenge2: Value = client
        .post(format!("{base}/api/v1/auth/login"))
        .json(&serde_json::json!({ "email": email, "password": password }))
        .send()
        .await
        .expect("login mfa 2")
        .json()
        .await
        .expect("challenge 2");
    let mfa_token2 = challenge2["mfa_token"].as_str().expect("mfa_token2");
    let fresh = new_codes[0].as_str().expect("fresh code");
    let verified: Value = client
        .post(format!("{base}/api/v1/auth/mfa/verify"))
        .json(&serde_json::json!({
            "mfa_token": mfa_token2,
            "code": fresh
        }))
        .send()
        .await
        .expect("verify fresh")
        .error_for_status()
        .expect("verify fresh ok")
        .json()
        .await
        .expect("verify json");
    assert!(verified["token"].as_str().is_some());
}
