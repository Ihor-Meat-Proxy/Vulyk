//! Shared login rate limiting with exponential backoff (#429).
//!
//! Counters live in Postgres so every API replica honors the same limit.

use sqlx::PgPool;

use crate::error::{AppError, AppResult};

const FAILURE_WINDOW_SECS: i64 = 15 * 60;
const BASE_LOCK_SECS: i64 = 2;
const MAX_LOCK_SECS: i64 = 15 * 60;
/// Failures before the first lockout is applied.
pub const LOCK_AFTER_FAILURES: u32 = 5;

/// Login throttle facade (state is shared via Postgres).
#[derive(Clone, Default)]
pub struct LoginThrottle;

impl LoginThrottle {
    pub fn new() -> Self {
        Self
    }

    fn key(email: &str, client_ip: Option<&str>) -> String {
        match client_ip {
            Some(ip) if !ip.is_empty() => format!("{email}|{ip}"),
            _ => email.to_string(),
        }
    }

    fn lock_secs(failures: u32) -> Option<i64> {
        if failures < LOCK_AFTER_FAILURES {
            return None;
        }
        let excess = failures - LOCK_AFTER_FAILURES;
        let secs = BASE_LOCK_SECS
            .saturating_mul(2i64.saturating_pow(excess.min(16)))
            .min(MAX_LOCK_SECS);
        Some(secs.max(1))
    }

    /// Reject with 429 when the key is currently locked out.
    pub async fn check(
        &self,
        pool: &PgPool,
        email: &str,
        client_ip: Option<&str>,
    ) -> AppResult<()> {
        let key = Self::key(email, client_ip);
        let remaining: Option<i64> = sqlx::query_scalar(
            r#"SELECT GREATEST(
                   CEIL(EXTRACT(EPOCH FROM (locked_until - NOW()))),
                   1
               )::bigint
               FROM login_throttle
               WHERE key = $1 AND locked_until IS NOT NULL AND locked_until > NOW()"#,
        )
        .bind(&key)
        .fetch_optional(pool)
        .await?;
        if let Some(secs) = remaining {
            return Err(AppError::TooManyRequests(format!(
                "too many login attempts; try again in {secs}s"
            )));
        }
        Ok(())
    }

    pub async fn record_failure(&self, pool: &PgPool, email: &str, client_ip: Option<&str>) {
        let key = Self::key(email, client_ip);
        let result = sqlx::query_scalar::<_, i32>(
            r#"INSERT INTO login_throttle (key, failures, window_started, locked_until, updated_at)
               VALUES ($1, 1, NOW(), NULL, NOW())
               ON CONFLICT (key) DO UPDATE SET
                 failures = CASE
                   WHEN login_throttle.window_started IS NOT NULL
                        AND login_throttle.window_started
                            > NOW() - make_interval(secs => $2::int)
                   THEN login_throttle.failures + 1
                   ELSE 1
                 END,
                 window_started = CASE
                   WHEN login_throttle.window_started IS NOT NULL
                        AND login_throttle.window_started
                            > NOW() - make_interval(secs => $2::int)
                   THEN login_throttle.window_started
                   ELSE NOW()
                 END,
                 updated_at = NOW()
               RETURNING failures"#,
        )
        .bind(&key)
        .bind(FAILURE_WINDOW_SECS as i32)
        .fetch_one(pool)
        .await;

        let Ok(failures) = result else {
            tracing::warn!("login throttle record_failure failed");
            return;
        };
        let failures = u32::try_from(failures).unwrap_or(u32::MAX);
        if let Some(secs) = Self::lock_secs(failures) {
            let _ = sqlx::query(
                r#"UPDATE login_throttle
                   SET locked_until = NOW() + make_interval(secs => $2::int),
                       updated_at = NOW()
                   WHERE key = $1"#,
            )
            .bind(&key)
            .bind(secs as i32)
            .execute(pool)
            .await;
        }
    }

    pub async fn record_success(&self, pool: &PgPool, email: &str, client_ip: Option<&str>) {
        let key = Self::key(email, client_ip);
        let _ = sqlx::query("DELETE FROM login_throttle WHERE key = $1")
            .bind(&key)
            .execute(pool)
            .await;
    }

    /// Current failure count for tests / diagnostics (0 when absent).
    pub async fn failure_count(
        &self,
        pool: &PgPool,
        email: &str,
        client_ip: Option<&str>,
    ) -> AppResult<u32> {
        let key = Self::key(email, client_ip);
        let n: Option<i32> = sqlx::query_scalar(
            r#"SELECT failures FROM login_throttle
               WHERE key = $1
                 AND window_started IS NOT NULL
                 AND window_started > NOW() - make_interval(secs => $2::int)"#,
        )
        .bind(&key)
        .bind(FAILURE_WINDOW_SECS as i32)
        .fetch_optional(pool)
        .await?;
        Ok(n.unwrap_or(0).max(0) as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_secs_ramps_after_threshold() {
        assert_eq!(LoginThrottle::lock_secs(LOCK_AFTER_FAILURES - 1), None);
        assert_eq!(LoginThrottle::lock_secs(LOCK_AFTER_FAILURES), Some(2));
        assert_eq!(LoginThrottle::lock_secs(LOCK_AFTER_FAILURES + 1), Some(4));
        assert_eq!(
            LoginThrottle::lock_secs(LOCK_AFTER_FAILURES + 20),
            Some(MAX_LOCK_SECS)
        );
    }
}
