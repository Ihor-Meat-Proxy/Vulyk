//! #429: login throttle counters must be shared across connections/replicas
//! (Postgres), not per-process memory.

use uuid::Uuid;

use vulyk_api::auth::{LoginThrottle, LOCK_AFTER_FAILURES};
use vulyk_api::error::AppError;

async fn connect_pool() -> sqlx::PgPool {
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set for integration tests");
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect db");
    vulyk_api::db::migrate(&pool).await.expect("migrate");
    pool
}

/// Two independent throttle handles (simulating two API replicas) share one
/// failure counter. Fails on the pre-fix in-memory path where each process
/// would count separately.
#[tokio::test]
async fn two_throttle_handles_share_failure_count() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let pool_a = connect_pool().await;
    let pool_b = pool_a.clone();
    let email = format!("shared-{}@example.com", Uuid::new_v4());

    let a = LoginThrottle::new();
    let b = LoginThrottle::new();

    a.record_failure(&pool_a, &email, None).await;
    a.record_failure(&pool_a, &email, None).await;
    b.record_failure(&pool_b, &email, None).await;

    let count_a = a
        .failure_count(&pool_a, &email, None)
        .await
        .expect("count a");
    let count_b = b
        .failure_count(&pool_b, &email, None)
        .await
        .expect("count b");
    assert_eq!(count_a, 3, "replica A must see failures recorded on A+B");
    assert_eq!(count_b, 3, "replica B must see the same shared count");
    eprintln!("shared throttle failures via two handles: {count_a}");
}

/// Lockout after LOCK_AFTER_FAILURES is visible to a second handle.
#[tokio::test]
async fn shared_lockout_visible_across_handles() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let pool = connect_pool().await;
    let email = format!("lock-{}@example.com", Uuid::new_v4());
    let writer = LoginThrottle::new();
    let reader = LoginThrottle::new();

    for _ in 0..LOCK_AFTER_FAILURES {
        assert!(writer.check(&pool, &email, None).await.is_ok());
        writer.record_failure(&pool, &email, None).await;
    }

    let err = reader
        .check(&pool, &email, None)
        .await
        .expect_err("second handle must see lockout");
    assert!(
        matches!(err, AppError::TooManyRequests(_)),
        "expected TooManyRequests, got {err:?}"
    );

    writer.record_success(&pool, &email, None).await;
    assert!(
        reader.check(&pool, &email, None).await.is_ok(),
        "success on one handle must clear lock for others"
    );
}
