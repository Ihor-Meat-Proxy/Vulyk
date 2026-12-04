//! #428: OAuth `state` must be single-use — consume with DELETE … RETURNING so
//! concurrent callbacks cannot both redeem the same value.

use std::sync::Arc;

use uuid::Uuid;

use vulyk_api::error::AppError;
use vulyk_api::sso;

async fn connect_pool() -> sqlx::PgPool {
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set for integration tests");
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect db");
    vulyk_api::db::migrate(&pool).await.expect("migrate");
    pool
}

async fn seed_oauth_state(pool: &sqlx::PgPool, state: &str) -> Uuid {
    let provider_id: Uuid =
        sqlx::query_scalar("SELECT id FROM sso_providers WHERE provider_key = 'github' LIMIT 1")
            .fetch_one(pool)
            .await
            .expect("seeded github SSO provider");

    sqlx::query(
        r#"INSERT INTO oauth_states (state, provider_id, nonce, redirect_to, code_verifier, expires_at)
           VALUES ($1, $2, 'n', '/app', 'cv', NOW() + INTERVAL '10 minutes')
           ON CONFLICT (state) DO UPDATE
             SET provider_id = EXCLUDED.provider_id,
                 expires_at = EXCLUDED.expires_at"#,
    )
    .bind(state)
    .bind(provider_id)
    .execute(pool)
    .await
    .expect("insert oauth_states");

    provider_id
}

/// Sequential replay of the same state must fail after the first consume.
#[tokio::test]
async fn oauth_state_cannot_be_consumed_twice() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let pool = connect_pool().await;
    let state = format!("once-{}", Uuid::new_v4());
    let provider_id = seed_oauth_state(&pool, &state).await;

    let first = sso::consume_oauth_state(&pool, &state)
        .await
        .expect("first consume");
    assert_eq!(first.provider_id, provider_id);

    let second = sso::consume_oauth_state(&pool, &state)
        .await
        .expect_err("second consume must fail");
    assert!(
        matches!(second, AppError::Unauthorized(_)),
        "expected Unauthorized on replay, got {second:?}"
    );

    let remaining: i64 =
        sqlx::query_scalar("SELECT COUNT(*)::bigint FROM oauth_states WHERE state = $1")
            .bind(&state)
            .fetch_one(&pool)
            .await
            .expect("count");
    assert_eq!(remaining, 0, "row must be gone after atomic consume");
}

/// Concurrent consumers of one state: exactly one wins (security race).
/// Fails on the pre-fix select-then-delete path where both can SELECT first.
#[tokio::test]
async fn concurrent_oauth_state_consume_is_single_winner() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let pool = Arc::new(connect_pool().await);
    let rounds = 40usize;
    let mut double_wins = 0usize;

    for i in 0..rounds {
        let state = format!("race-{i}-{}", Uuid::new_v4());
        let _ = seed_oauth_state(&pool, &state).await;

        let p1 = pool.clone();
        let p2 = pool.clone();
        let s1 = state.clone();
        let s2 = state.clone();
        let (a, b) = tokio::join!(
            async move { sso::consume_oauth_state(&p1, &s1).await },
            async move { sso::consume_oauth_state(&p2, &s2).await },
        );

        let wins = u8::from(a.is_ok()) + u8::from(b.is_ok());
        assert!(
            wins >= 1,
            "at least one concurrent consume must succeed (round {i})"
        );
        if wins > 1 {
            double_wins += 1;
        } else {
            // The loser must be Unauthorized (invalid/expired/already used).
            let err = if a.is_err() {
                a.err().unwrap()
            } else {
                b.err().unwrap()
            };
            assert!(
                matches!(err, AppError::Unauthorized(_)),
                "loser must be Unauthorized, got {err:?}"
            );
        }
    }

    assert_eq!(
        double_wins, 0,
        "expected 0 double-wins across {rounds} races; got {double_wins} (select-then-delete regresses)"
    );
    eprintln!("oauth state races={rounds} double_wins={double_wins}");
}
