//! Demo user membership on sample projects must not depend on seed order (#543).

use std::sync::OnceLock;
use std::time::Duration;

use serde_json::Value;
use tokio::sync::Mutex;
use vulyk_api::auth::{hash_password, verify_password};
use vulyk_api::sample_seed::seed_sample_projects_forced;
use vulyk_api::seed::reconcile_demo_user;

fn test_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

async fn lock_tests() -> tokio::sync::MutexGuard<'static, ()> {
    // Shared demo email + VULYK_DEMO_* env; serialize this file's tests.
    test_lock().lock().await
}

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
            jwt_secret: "test-secret-sample-membership".into(),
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

fn demo_email() -> String {
    std::env::var("VULYK_DEMO_EMAIL")
        .unwrap_or_else(|_| "user@vulyk.local".into())
        .to_lowercase()
}

/// Unique per call so CodeQL does not flag a hard-coded credential.
fn test_password() -> String {
    format!("demo-{}", uuid::Uuid::new_v4())
}

async fn insert_demo(pool: &sqlx::PgPool, email: &str, password: &str) -> uuid::Uuid {
    let hash = hash_password(password).expect("hash");
    sqlx::query_scalar(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, $2, $3, FALSE)
           ON CONFLICT (email) DO UPDATE
             SET password_hash = EXCLUDED.password_hash,
                 disabled_at = NULL
           RETURNING id"#,
    )
    .bind(email)
    .bind("Demo User")
    .bind(hash)
    .fetch_one(pool)
    .await
    .expect("insert demo")
}

/// Ensure may reconcile the demo password; pin it back for login assertions.
async fn set_demo_password(pool: &sqlx::PgPool, email: &str, password: &str) {
    let hash = hash_password(password).expect("hash");
    sqlx::query(
        r#"UPDATE users
           SET password_hash = $2,
               must_change_password = FALSE,
               disabled_at = NULL,
               updated_at = NOW()
           WHERE email = $1 AND is_system_admin = FALSE"#,
    )
    .bind(email)
    .bind(hash)
    .execute(pool)
    .await
    .expect("set demo password");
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

async fn list_project_keys(client: &reqwest::Client, base: &str, token: &str) -> Vec<String> {
    let projects: Value = client
        .get(format!("{base}/api/v1/projects"))
        .bearer_auth(token)
        .send()
        .await
        .expect("list projects")
        .error_for_status()
        .expect("list ok")
        .json()
        .await
        .expect("list json");
    projects
        .as_array()
        .expect("array")
        .iter()
        .filter_map(|p| p.get("key").and_then(|k| k.as_str()).map(str::to_string))
        .collect()
}

async fn demo_membership_count(pool: &sqlx::PgPool, email: &str) -> i64 {
    sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint
           FROM memberships m
           JOIN users u ON u.id = m.user_id
           JOIN projects p ON p.id = m.project_id
           WHERE u.email = $1
             AND p.is_sample = TRUE
             AND m.role = 'test_automation_engineer'"#,
    )
    .bind(email)
    .fetch_one(pool)
    .await
    .expect("count")
}

async fn clear_demo_memberships(pool: &sqlx::PgPool, email: &str) {
    let _ = sqlx::query(
        r#"DELETE FROM memberships m
           USING users u
           WHERE m.user_id = u.id AND u.email = $1"#,
    )
    .bind(email)
    .execute(pool)
    .await;
}

#[tokio::test]
async fn sample_projects_first_then_demo_user_gets_membership_on_ensure() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let _guard = lock_tests().await;

    let (base, pool) = spawn_app(true).await;
    let client = reqwest::Client::new();
    let email = demo_email();
    let password = test_password();

    clear_demo_memberships(&pool, &email).await;

    seed_sample_projects_forced(&pool, "en")
        .await
        .expect("seed samples before demo");

    insert_demo(&pool, &email, &password).await;

    seed_sample_projects_forced(&pool, "en")
        .await
        .expect("re-ensure samples after demo exists");

    set_demo_password(&pool, &email, &password).await;
    let token = login(&client, &base, &email, &password).await;
    let keys = list_project_keys(&client, &base, &token).await;
    assert!(
        keys.iter().any(|k| k == "KYIV_CONCERT_2026"),
        "expected KYIV_CONCERT_2026, got {keys:?}"
    );
    assert!(
        keys.iter().any(|k| k == "VULYK_QA"),
        "expected VULYK_QA, got {keys:?}"
    );
}

#[tokio::test]
async fn demo_user_first_then_sample_ensure_lists_samples() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let _guard = lock_tests().await;

    let (base, pool) = spawn_app(true).await;
    let client = reqwest::Client::new();
    let email = demo_email();
    let password = test_password();

    clear_demo_memberships(&pool, &email).await;

    insert_demo(&pool, &email, &password).await;
    seed_sample_projects_forced(&pool, "en")
        .await
        .expect("seed samples with demo present");

    set_demo_password(&pool, &email, &password).await;
    let token = login(&client, &base, &email, &password).await;
    let keys = list_project_keys(&client, &base, &token).await;
    assert!(
        keys.iter().any(|k| k == "KYIV_CONCERT_2026"),
        "expected KYIV_CONCERT_2026, got {keys:?}"
    );
    assert!(
        keys.iter().any(|k| k == "VULYK_QA"),
        "expected VULYK_QA, got {keys:?}"
    );
}

#[tokio::test]
async fn sample_ensure_reconciles_stale_demo_password() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let _guard = lock_tests().await;

    let (_base, pool) = spawn_app(true).await;
    let email = demo_email();
    let documented = test_password();
    let stale = test_password();
    let prev = std::env::var("VULYK_DEMO_PASSWORD").ok();
    // SAFETY: tests in this file are serialized via lock_tests.
    std::env::set_var("VULYK_DEMO_PASSWORD", &documented);

    // Ensure demo exists with a non-documented password.
    let hash = hash_password(&stale).expect("hash stale");
    let insert = sqlx::query(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin, must_change_password)
           VALUES ($1, 'Demo User', $2, FALSE, TRUE)
           ON CONFLICT (email) DO UPDATE
             SET password_hash = EXCLUDED.password_hash,
                 must_change_password = TRUE,
                 is_system_admin = FALSE,
                 disabled_at = NULL"#,
    )
    .bind(&email)
    .bind(&hash)
    .execute(&pool)
    .await;

    let seed = seed_sample_projects_forced(&pool, "en").await;

    let stored: Result<String, _> = sqlx::query_scalar(
        "SELECT password_hash FROM users WHERE email = $1 AND is_system_admin = FALSE",
    )
    .bind(&email)
    .fetch_one(&pool)
    .await;

    let second = reconcile_demo_user(&pool).await;
    let stored2: Result<String, _> = sqlx::query_scalar(
        "SELECT password_hash FROM users WHERE email = $1 AND is_system_admin = FALSE",
    )
    .bind(&email)
    .fetch_one(&pool)
    .await;

    match prev {
        Some(v) => std::env::set_var("VULYK_DEMO_PASSWORD", v),
        None => std::env::remove_var("VULYK_DEMO_PASSWORD"),
    }

    insert.expect("stale demo");
    seed.expect("ensure reconciles password");
    let stored = stored.expect("hash");
    assert!(
        verify_password(&documented, &stored).expect("verify"),
        "demo password should match VULYK_DEMO_PASSWORD after ensure"
    );
    assert!(
        !verify_password(&stale, &stored).expect("verify stale"),
        "stale password must no longer verify"
    );
    second.expect("second reconcile");
    let stored2 = stored2.expect("hash2");
    assert!(verify_password(&documented, &stored2).expect("verify2"));
}

#[tokio::test]
async fn sample_membership_ensure_is_idempotent() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let _guard = lock_tests().await;

    let (_base, pool) = spawn_app(true).await;
    let email = demo_email();
    let password = test_password();

    clear_demo_memberships(&pool, &email).await;

    insert_demo(&pool, &email, &password).await;
    seed_sample_projects_forced(&pool, "en")
        .await
        .expect("first ensure");
    let once = demo_membership_count(&pool, &email).await;
    assert!(
        once >= 2,
        "expected memberships on both samples, got {once}"
    );

    seed_sample_projects_forced(&pool, "en")
        .await
        .expect("second ensure");
    let twice = demo_membership_count(&pool, &email).await;
    assert_eq!(once, twice, "ensure twice must not duplicate memberships");
}
