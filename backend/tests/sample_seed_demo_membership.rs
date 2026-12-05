//! Demo user membership on sample projects must not depend on seed order (#543).

use std::time::Duration;

use serde_json::Value;
use vulyk_api::auth::hash_password;
use vulyk_api::sample_seed::seed_sample_projects_forced;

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

#[tokio::test]
async fn sample_projects_first_then_demo_user_gets_membership_on_ensure() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }

    let (base, pool) = spawn_app(true).await;
    let client = reqwest::Client::new();
    let email = demo_email();
    let password = "Demo-Password-1!";

    // Remove any leftover demo memberships from prior runs on this shared DB.
    let _ = sqlx::query(
        r#"DELETE FROM memberships m
           USING users u
           WHERE m.user_id = u.id AND u.email = $1"#,
    )
    .bind(&email)
    .execute(&pool)
    .await;

    seed_sample_projects_forced(&pool, "en")
        .await
        .expect("seed samples before demo");

    insert_demo(&pool, &email, password).await;

    seed_sample_projects_forced(&pool, "en")
        .await
        .expect("re-ensure samples after demo exists");

    let token = login(&client, &base, &email, password).await;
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

    let (base, pool) = spawn_app(true).await;
    let client = reqwest::Client::new();
    let email = demo_email();
    let password = "Demo-Password-1!";

    let _ = sqlx::query(
        r#"DELETE FROM memberships m
           USING users u
           WHERE m.user_id = u.id AND u.email = $1"#,
    )
    .bind(&email)
    .execute(&pool)
    .await;

    insert_demo(&pool, &email, password).await;
    seed_sample_projects_forced(&pool, "en")
        .await
        .expect("seed samples with demo present");

    let token = login(&client, &base, &email, password).await;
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
async fn sample_membership_ensure_is_idempotent() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }

    let (_base, pool) = spawn_app(true).await;
    let email = demo_email();
    let password = "Demo-Password-1!";

    let _ = sqlx::query(
        r#"DELETE FROM memberships m
           USING users u
           WHERE m.user_id = u.id AND u.email = $1"#,
    )
    .bind(&email)
    .execute(&pool)
    .await;

    insert_demo(&pool, &email, password).await;
    seed_sample_projects_forced(&pool, "en")
        .await
        .expect("first ensure");
    let once = demo_membership_count(&pool, &email).await;
    assert!(once >= 2, "expected memberships on both samples, got {once}");

    seed_sample_projects_forced(&pool, "en")
        .await
        .expect("second ensure");
    let twice = demo_membership_count(&pool, &email).await;
    assert_eq!(once, twice, "ensure twice must not duplicate memberships");
}
