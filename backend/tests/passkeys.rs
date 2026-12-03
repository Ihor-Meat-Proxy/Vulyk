//! Passkey (WebAuthn) register → authenticate via SoftPasskey (Part of #458).

use std::sync::Mutex;
use std::time::Duration;

use serde_json::Value;
use url::Url;
use vulyk_api::auth::hash_password;
use webauthn_authenticator_rs::prelude::WebauthnAuthenticator;
use webauthn_authenticator_rs::softpasskey::SoftPasskey;
use webauthn_rs::prelude::{CreationChallengeResponse, RequestChallengeResponse};

static ENV_LOCK: Mutex<()> = Mutex::new(());

async fn spawn_app() -> (String, sqlx::PgPool) {
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set for integration tests");
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect db");
    vulyk_api::db::migrate(&pool).await.expect("migrate");

    let state = vulyk_api::routes::AppState {
        pool: pool.clone(),
        secrets: vulyk_api::crypto::SecretsKey::parse("test-secrets-key-passkeys"),
        auth: vulyk_api::auth::AuthConfig {
            required: true,
            jwt_secret: "test-secret-passkeys".into(),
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
    format!("passkey-{}", uuid::Uuid::new_v4())
}

async fn insert_user(pool: &sqlx::PgPool, email: &str, password: &str) -> uuid::Uuid {
    let hash = hash_password(password).expect("hash");
    sqlx::query_scalar(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, $2, $3, FALSE)
           RETURNING id"#,
    )
    .bind(email)
    .bind("Passkey User")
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
async fn register_list_rename_delete_and_authenticate_with_softpasskey() {
    let _guard = ENV_LOCK.lock().unwrap();
    // SoftPasskey requires a domainful origin (not 127.0.0.1).
    std::env::set_var("VULYK_BASE_URL", "http://localhost:8080");
    std::env::set_var("VULYK_WEBAUTHN_RP_ID", "localhost");
    std::env::set_var("VULYK_WEBAUTHN_RP_ORIGIN", "http://localhost:8080");

    let (base, pool) = spawn_app().await;
    let client = reqwest::Client::new();
    let email = unique_email("pk");
    let password = test_password();
    insert_user(&pool, &email, &password).await;
    let token = login_token(&client, &base, &email, &password).await;

    let begin: Value = client
        .post(format!("{base}/api/v1/auth/passkeys/register/begin"))
        .bearer_auth(&token)
        .send()
        .await
        .expect("begin")
        .error_for_status()
        .expect("begin ok")
        .json()
        .await
        .expect("begin json");
    let challenge_id = begin["challenge_id"].as_str().expect("challenge_id");
    let options: CreationChallengeResponse =
        serde_json::from_value(begin["options"].clone()).expect("ccr");

    let mut authenticator = WebauthnAuthenticator::new(SoftPasskey::new(true));
    let origin = Url::parse("http://localhost:8080").expect("origin");
    let reg_cred = authenticator
        .do_registration(origin.clone(), options)
        .expect("soft register");

    let created: Value = client
        .post(format!("{base}/api/v1/auth/passkeys/register/finish"))
        .bearer_auth(&token)
        .json(&serde_json::json!({
            "challenge_id": challenge_id,
            "credential": reg_cred,
            "name": "Soft key"
        }))
        .send()
        .await
        .expect("finish")
        .error_for_status()
        .expect("finish ok")
        .json()
        .await
        .expect("finish json");
    assert_eq!(created["name"], "Soft key");
    let passkey_id = created["id"].as_str().expect("id");

    let listed: Value = client
        .get(format!("{base}/api/v1/auth/passkeys"))
        .bearer_auth(&token)
        .send()
        .await
        .expect("list")
        .error_for_status()
        .expect("list ok")
        .json()
        .await
        .expect("list json");
    assert_eq!(listed.as_array().expect("arr").len(), 1);

    let renamed: Value = client
        .patch(format!("{base}/api/v1/auth/passkeys/{passkey_id}"))
        .bearer_auth(&token)
        .json(&serde_json::json!({ "name": "Laptop" }))
        .send()
        .await
        .expect("rename")
        .error_for_status()
        .expect("rename ok")
        .json()
        .await
        .expect("rename json");
    assert_eq!(renamed["name"], "Laptop");

    // Identified authentication (email + allowCredentials) — covers YubiKey-style.
    let auth_begin: Value = client
        .post(format!("{base}/api/v1/auth/passkeys/authenticate/begin"))
        .json(&serde_json::json!({ "email": email, "conditional": false }))
        .send()
        .await
        .expect("auth begin")
        .error_for_status()
        .expect("auth begin ok")
        .json()
        .await
        .expect("auth begin json");
    let auth_challenge = auth_begin["challenge_id"].as_str().expect("auth challenge");
    let req_opts: RequestChallengeResponse =
        serde_json::from_value(auth_begin["options"].clone()).expect("rcr");
    let assertion = authenticator
        .do_authentication(origin, req_opts)
        .expect("soft auth");

    let auth_resp = client
        .post(format!("{base}/api/v1/auth/passkeys/authenticate/finish"))
        .json(&serde_json::json!({
            "challenge_id": auth_challenge,
            "credential": assertion
        }))
        .send()
        .await
        .expect("auth finish");
    assert_eq!(auth_resp.status(), 200);
    let auth_body: Value = auth_resp.json().await.expect("auth json");
    assert!(auth_body["token"].as_str().is_some());
    assert_eq!(auth_body["user"]["email"], email);

    // Password login still works — passkey is additive.
    let _ = login_token(&client, &base, &email, &password).await;

    let del = client
        .delete(format!("{base}/api/v1/auth/passkeys/{passkey_id}"))
        .bearer_auth(&token)
        .send()
        .await
        .expect("delete");
    assert_eq!(del.status(), 204);

    let listed_after: Value = client
        .get(format!("{base}/api/v1/auth/passkeys"))
        .bearer_auth(&token)
        .send()
        .await
        .expect("list2")
        .error_for_status()
        .expect("list2 ok")
        .json()
        .await
        .expect("list2 json");
    assert!(listed_after.as_array().expect("arr").is_empty());
}

#[tokio::test]
async fn authenticate_begin_unknown_email_is_401() {
    let _guard = ENV_LOCK.lock().unwrap();
    std::env::set_var("VULYK_BASE_URL", "http://localhost:8080");
    std::env::set_var("VULYK_WEBAUTHN_RP_ID", "localhost");
    std::env::set_var("VULYK_WEBAUTHN_RP_ORIGIN", "http://localhost:8080");

    let (base, _pool) = spawn_app().await;
    let client = reqwest::Client::new();
    let resp = client
        .post(format!("{base}/api/v1/auth/passkeys/authenticate/begin"))
        .json(&serde_json::json!({ "email": "nobody@example.com" }))
        .send()
        .await
        .expect("send");
    assert_eq!(resp.status(), 401);
}

#[tokio::test]
async fn passkey_error_paths_and_discoverable_begin() {
    let _guard = ENV_LOCK.lock().unwrap();
    std::env::set_var("VULYK_BASE_URL", "http://localhost:8080");
    std::env::set_var("VULYK_WEBAUTHN_RP_ID", "localhost");
    std::env::set_var("VULYK_WEBAUTHN_RP_ORIGIN", "http://localhost:8080");

    let (base, pool) = spawn_app().await;
    let client = reqwest::Client::new();
    let email = unique_email("pk-err");
    let password = test_password();
    let user_id = insert_user(&pool, &email, &password).await;
    let token = login_token(&client, &base, &email, &password).await;

    // Discoverable begin (no email) → 200
    let disc: Value = client
        .post(format!("{base}/api/v1/auth/passkeys/authenticate/begin"))
        .json(&serde_json::json!({ "conditional": true }))
        .send()
        .await
        .expect("disc begin")
        .error_for_status()
        .expect("disc begin ok")
        .json()
        .await
        .expect("disc json");
    assert!(disc["challenge_id"].as_str().is_some());
    assert_eq!(disc["options"]["mediation"].as_str(), Some("conditional"));

    // Rename empty name → 400 (need a real passkey id first via a throwaway begin is not enough)
    // Use a random id: empty name is validated before the lookup.
    let missing = uuid::Uuid::new_v4();
    assert_eq!(
        client
            .patch(format!("{base}/api/v1/auth/passkeys/{missing}"))
            .bearer_auth(&token)
            .json(&serde_json::json!({ "name": "   " }))
            .send()
            .await
            .expect("empty rename")
            .status(),
        400
    );

    // Rename / delete missing → 404
    assert_eq!(
        client
            .patch(format!("{base}/api/v1/auth/passkeys/{missing}"))
            .bearer_auth(&token)
            .json(&serde_json::json!({ "name": "x" }))
            .send()
            .await
            .expect("patch")
            .status(),
        404
    );
    assert_eq!(
        client
            .delete(format!("{base}/api/v1/auth/passkeys/{missing}"))
            .bearer_auth(&token)
            .send()
            .await
            .expect("del")
            .status(),
        404
    );

    // Empty name → 400
    let begin: Value = client
        .post(format!("{base}/api/v1/auth/passkeys/register/begin"))
        .bearer_auth(&token)
        .send()
        .await
        .expect("begin")
        .error_for_status()
        .expect("begin ok")
        .json()
        .await
        .expect("begin json");
    let challenge_id = begin["challenge_id"].as_str().expect("challenge_id");
    let options: CreationChallengeResponse =
        serde_json::from_value(begin["options"].clone()).expect("ccr");
    let mut authenticator = WebauthnAuthenticator::new(SoftPasskey::new(true));
    let origin = Url::parse("http://localhost:8080").expect("origin");
    let reg_cred = authenticator
        .do_registration(origin, options)
        .expect("soft register");

    assert_eq!(
        client
            .post(format!("{base}/api/v1/auth/passkeys/register/finish"))
            .bearer_auth(&token)
            .json(&serde_json::json!({
                "challenge_id": challenge_id,
                "credential": reg_cred,
                "name": "   "
            }))
            .send()
            .await
            .expect("empty name")
            .status(),
        400
    );

    // Finish with garbage credential after a fresh begin → 400
    let begin2: Value = client
        .post(format!("{base}/api/v1/auth/passkeys/register/begin"))
        .bearer_auth(&token)
        .send()
        .await
        .expect("begin2")
        .error_for_status()
        .expect("begin2 ok")
        .json()
        .await
        .expect("begin2 json");
    assert_eq!(
        client
            .post(format!("{base}/api/v1/auth/passkeys/register/finish"))
            .bearer_auth(&token)
            .json(&serde_json::json!({
                "challenge_id": begin2["challenge_id"],
                "credential": { "type": "public-key", "id": "nope" },
                "name": "Bad"
            }))
            .send()
            .await
            .expect("bad cred")
            .status(),
        400
    );

    // Authenticate finish with unknown challenge → 401
    assert_eq!(
        client
            .post(format!("{base}/api/v1/auth/passkeys/authenticate/finish"))
            .json(&serde_json::json!({
                "challenge_id": uuid::Uuid::new_v4(),
                "credential": { "type": "public-key", "id": "nope" }
            }))
            .send()
            .await
            .expect("auth finish")
            .status(),
        401
    );

    // Authenticate finish with bad credential JSON after real begin → 400
    let auth_begin: Value = client
        .post(format!("{base}/api/v1/auth/passkeys/authenticate/begin"))
        .json(&serde_json::json!({}))
        .send()
        .await
        .expect("auth begin")
        .error_for_status()
        .expect("auth begin ok")
        .json()
        .await
        .expect("auth begin json");
    assert_eq!(
        client
            .post(format!("{base}/api/v1/auth/passkeys/authenticate/finish"))
            .json(&serde_json::json!({
                "challenge_id": auth_begin["challenge_id"],
                "credential": { "not": "a credential" }
            }))
            .send()
            .await
            .expect("bad auth cred")
            .status(),
        400
    );

    // Disabled user → 403 on identified begin
    sqlx::query("UPDATE users SET disabled_at = NOW() WHERE id = $1")
        .bind(user_id)
        .execute(&pool)
        .await
        .expect("disable");
    assert_eq!(
        client
            .post(format!("{base}/api/v1/auth/passkeys/authenticate/begin"))
            .json(&serde_json::json!({ "email": email }))
            .send()
            .await
            .expect("disabled")
            .status(),
        403
    );
}

#[tokio::test]
async fn authenticate_finish_disabled_user_is_403() {
    let _guard = ENV_LOCK.lock().unwrap();
    std::env::set_var("VULYK_BASE_URL", "http://localhost:8080");
    std::env::set_var("VULYK_WEBAUTHN_RP_ID", "localhost");
    std::env::set_var("VULYK_WEBAUTHN_RP_ORIGIN", "http://localhost:8080");

    let (base, pool) = spawn_app().await;
    let client = reqwest::Client::new();
    let email = unique_email("pk-dis");
    let password = test_password();
    let user_id = insert_user(&pool, &email, &password).await;
    let token = login_token(&client, &base, &email, &password).await;

    let begin: Value = client
        .post(format!("{base}/api/v1/auth/passkeys/register/begin"))
        .bearer_auth(&token)
        .send()
        .await
        .expect("begin")
        .error_for_status()
        .expect("begin ok")
        .json()
        .await
        .expect("begin json");
    let options: CreationChallengeResponse =
        serde_json::from_value(begin["options"].clone()).expect("ccr");
    let mut authenticator = WebauthnAuthenticator::new(SoftPasskey::new(true));
    let origin = Url::parse("http://localhost:8080").expect("origin");
    let reg_cred = authenticator
        .do_registration(origin.clone(), options)
        .expect("soft register");
    client
        .post(format!("{base}/api/v1/auth/passkeys/register/finish"))
        .bearer_auth(&token)
        .json(&serde_json::json!({
            "challenge_id": begin["challenge_id"],
            "credential": reg_cred,
            "name": "Disable me"
        }))
        .send()
        .await
        .expect("finish")
        .error_for_status()
        .expect("finish ok");

    let auth_begin: Value = client
        .post(format!("{base}/api/v1/auth/passkeys/authenticate/begin"))
        .json(&serde_json::json!({ "email": email }))
        .send()
        .await
        .expect("auth begin")
        .error_for_status()
        .expect("auth begin ok")
        .json()
        .await
        .expect("auth begin json");
    let req_opts: RequestChallengeResponse =
        serde_json::from_value(auth_begin["options"].clone()).expect("rcr");
    let assertion = authenticator
        .do_authentication(origin, req_opts)
        .expect("soft auth");

    sqlx::query("UPDATE users SET disabled_at = NOW() WHERE id = $1")
        .bind(user_id)
        .execute(&pool)
        .await
        .expect("disable");

    assert_eq!(
        client
            .post(format!("{base}/api/v1/auth/passkeys/authenticate/finish"))
            .json(&serde_json::json!({
                "challenge_id": auth_begin["challenge_id"],
                "credential": assertion
            }))
            .send()
            .await
            .expect("auth finish")
            .status(),
        403
    );
}

#[tokio::test]
async fn register_duplicate_credential_is_409() {
    let _guard = ENV_LOCK.lock().unwrap();
    std::env::set_var("VULYK_BASE_URL", "http://localhost:8080");
    std::env::set_var("VULYK_WEBAUTHN_RP_ID", "localhost");
    std::env::set_var("VULYK_WEBAUTHN_RP_ORIGIN", "http://localhost:8080");

    let (base, pool) = spawn_app().await;
    let client = reqwest::Client::new();
    let email = unique_email("pk-dup");
    let password = test_password();
    insert_user(&pool, &email, &password).await;
    let token = login_token(&client, &base, &email, &password).await;

    let begin: Value = client
        .post(format!("{base}/api/v1/auth/passkeys/register/begin"))
        .bearer_auth(&token)
        .send()
        .await
        .expect("begin")
        .error_for_status()
        .expect("begin ok")
        .json()
        .await
        .expect("begin json");
    let options: CreationChallengeResponse =
        serde_json::from_value(begin["options"].clone()).expect("ccr");
    let mut authenticator = WebauthnAuthenticator::new(SoftPasskey::new(true));
    let origin = Url::parse("http://localhost:8080").expect("origin");
    let reg_cred = authenticator
        .do_registration(origin, options)
        .expect("soft register");

    client
        .post(format!("{base}/api/v1/auth/passkeys/register/finish"))
        .bearer_auth(&token)
        .json(&serde_json::json!({
            "challenge_id": begin["challenge_id"],
            "credential": &reg_cred,
            "name": "First"
        }))
        .send()
        .await
        .expect("finish1")
        .error_for_status()
        .expect("finish1 ok");

    // Replay the same attestation against a new challenge → 400 (ceremony) or 409.
    // SoftPasskey creates a new credential each register; force 409 by inserting
    // the same credential_id row is awkward. Instead exclude-credentials makes a
    // second registration of the same SoftPasskey token fail at create time.
    // Cover 409 via direct conflict: second finish with cloned stored credential_id.
    let cred_id: Vec<u8> = sqlx::query_scalar(
        "SELECT credential_id FROM webauthn_credentials WHERE user_id = (SELECT id FROM users WHERE email = $1)",
    )
    .bind(&email)
    .fetch_one(&pool)
    .await
    .expect("cred id");

    let begin2: Value = client
        .post(format!("{base}/api/v1/auth/passkeys/register/begin"))
        .bearer_auth(&token)
        .send()
        .await
        .expect("begin2")
        .error_for_status()
        .expect("begin2 ok")
        .json()
        .await
        .expect("begin2 json");
    // Complete a second SoftPasskey registration, then swap credential_id in DB pre-insert
    // by re-using finish after manually inserting a conflicting unique key is hard.
    // Simpler: insert a conflicting row with the upcoming credential after soft register.
    let options2: CreationChallengeResponse =
        serde_json::from_value(begin2["options"].clone()).expect("ccr2");
    let mut authenticator2 = WebauthnAuthenticator::new(SoftPasskey::new(true));
    let origin2 = Url::parse("http://localhost:8080").expect("origin");
    let reg_cred2 = authenticator2
        .do_registration(origin2, options2)
        .expect("soft register 2");

    // Pre-seed a conflicting credential_id equal to what finish will store by
    // finishing once into a scratch user… easiest path: call finish twice is impossible
    // (challenge consumed). Cover 409 by inserting duplicate credential_id then finish.
    let _ = cred_id;
    let _ = reg_cred;
    // Parse the new credential id from reg_cred2 and insert a conflict row first.
    let raw_id = reg_cred2.raw_id.clone();
    let conflict_bytes: Vec<u8> = raw_id.into();
    sqlx::query(
        r#"INSERT INTO webauthn_credentials
             (user_id, credential_id, passkey_json, name, transports, backup_eligible, backup_state, sign_count)
           VALUES ($1, $2, '{}'::jsonb, 'conflict', '{}', false, false, 0)"#,
    )
    .bind(sqlx::query_scalar::<_, uuid::Uuid>("SELECT id FROM users WHERE email = $1")
        .bind(&email)
        .fetch_one(&pool)
        .await
        .expect("uid"))
    .bind(&conflict_bytes)
    .execute(&pool)
    .await
    .expect("conflict insert");

    assert_eq!(
        client
            .post(format!("{base}/api/v1/auth/passkeys/register/finish"))
            .bearer_auth(&token)
            .json(&serde_json::json!({
                "challenge_id": begin2["challenge_id"],
                "credential": reg_cred2,
                "name": "Second"
            }))
            .send()
            .await
            .expect("finish2")
            .status(),
        409
    );
}
