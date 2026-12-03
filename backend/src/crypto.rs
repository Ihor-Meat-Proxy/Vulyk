//! Envelope encryption for integration / LLM secrets at rest.
//!
//! Key material comes from `VULYK_SECRETS_KEY` (32-byte value, base64 or hex).
//! When unset in local/dev, a deterministic development key is used so compose
//! works. Production-like installs and auth-required boots **fail closed** if
//! the key is missing or is the well-known soft-fallback material.

#![allow(deprecated)]

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use rand::Rng;
use sha2::{Digest, Sha256};

use crate::auth::{production_like_deployment, require_auth_enabled};
use crate::error::{AppError, AppResult};

/// Historical soft-fallback passphrase (SHA-256 → AES key) used when
/// `VULYK_SECRETS_KEY` was unset. Upgrade sync writes this explicitly so
/// existing ciphertext still decrypts; production-like boots refuse it.
pub const SOFT_FALLBACK_SECRETS_KEY: &str = "vulyk-dev-secrets-key-not-for-prod";

/// Local Compose default from `install.sh ensure_compose_env` (allowed when
/// auth is on for local/dev; refused under production markers).
pub const COMPOSE_DEV_SECRETS_KEY: &str = "vulyk-compose-dev-secrets";

const DEV_KEY_MATERIAL: &[u8] = SOFT_FALLBACK_SECRETS_KEY.as_bytes();

#[derive(Clone, Debug)]
pub struct SecretsKey {
    key: [u8; 32],
}

impl SecretsKey {
    pub fn from_env() -> Self {
        let raw = std::env::var("VULYK_SECRETS_KEY").ok();
        let auth_required = require_auth_enabled();
        let production_like = production_like_deployment(
            std::env::var("VULYK_ENV").ok().as_deref(),
            std::env::var("VULYK_BASE_URL").ok().as_deref(),
        );
        match resolve_secrets_key(raw.as_deref(), auth_required, production_like) {
            Ok(key) => key,
            Err(msg) => panic!("{msg}"),
        }
    }

    pub fn parse(raw: &str) -> Self {
        if let Ok(bytes) = B64.decode(raw) {
            if bytes.len() == 32 {
                let mut key = [0u8; 32];
                key.copy_from_slice(&bytes);
                return Self { key };
            }
        }
        if let Ok(bytes) = hex::decode(raw) {
            if bytes.len() == 32 {
                let mut key = [0u8; 32];
                key.copy_from_slice(&bytes);
                return Self { key };
            }
        }
        // Passphrase → SHA-256
        Self {
            key: hash32(raw.as_bytes()),
        }
    }

    pub fn encrypt(&self, plaintext: &str) -> AppResult<(Vec<u8>, Vec<u8>)> {
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| AppError::BadRequest(format!("crypto init: {e}")))?;
        let mut nonce_bytes = [0u8; 12];
        rand::rng().fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ciphertext = cipher
            .encrypt(nonce, plaintext.as_bytes())
            .map_err(|e| AppError::BadRequest(format!("encrypt failed: {e}")))?;
        Ok((ciphertext, nonce_bytes.to_vec()))
    }

    /// Derive a 32-byte key for a labeled purpose (e.g. SAML login tracker sealing).
    pub fn derive_key32(&self, label: &str) -> [u8; 32] {
        let mut material = self.key.to_vec();
        material.extend_from_slice(label.as_bytes());
        hash32(&material)
    }

    pub fn decrypt(&self, ciphertext: &[u8], nonce: &[u8]) -> AppResult<String> {
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| AppError::BadRequest(format!("crypto init: {e}")))?;
        if nonce.len() != 12 {
            return Err(AppError::BadRequest("invalid nonce".into()));
        }
        let nonce = Nonce::from_slice(nonce);
        let plain = cipher
            .decrypt(nonce, ciphertext)
            .map_err(|_| AppError::BadRequest("decrypt failed".into()))?;
        String::from_utf8(plain).map_err(|_| AppError::BadRequest("invalid utf8 secret".into()))
    }
}

/// Soft-fallback / empty key material (historical unset → this AES key).
pub fn is_soft_fallback_secrets_key(raw: Option<&str>) -> bool {
    match raw.map(str::trim).filter(|s| !s.is_empty()) {
        None => true,
        Some(s) => s == SOFT_FALLBACK_SECRETS_KEY,
    }
}

/// Compose local-dev default; OK for auth-on local, not for production markers.
pub fn is_compose_dev_secrets_key(raw: &str) -> bool {
    raw.trim() == COMPOSE_DEV_SECRETS_KEY
}

/// Resolve the secrets key the same way boot does (testable fail-closed).
pub fn resolve_secrets_key(
    raw: Option<&str>,
    auth_required: bool,
    production_like: bool,
) -> Result<SecretsKey, String> {
    let trimmed = raw.map(str::trim).filter(|s| !s.is_empty());

    if production_like {
        match trimmed {
            None => {
                return Err(
                    "VULYK_SECRETS_KEY must be set to a non-default value under production markers \
                     (VULYK_ENV=production|prod or https VULYK_BASE_URL)"
                        .into(),
                );
            }
            Some(s) if is_soft_fallback_secrets_key(Some(s)) || is_compose_dev_secrets_key(s) => {
                return Err(
                    "VULYK_SECRETS_KEY must not be the development / Compose default under \
                     production markers (VULYK_ENV=production|prod or https VULYK_BASE_URL)"
                        .into(),
                );
            }
            Some(s) => return Ok(SecretsKey::parse(s)),
        }
    }

    if auth_required {
        match trimmed {
            None => {
                return Err(
                    "VULYK_SECRETS_KEY must be set to a non-default value when auth is required \
                     (VULYK_AUTH_REQUIRED / VULYK_REQUIRE_AUTH). Soft-fallback is only for \
                     local/dev without auth."
                        .into(),
                );
            }
            Some(s) if is_soft_fallback_secrets_key(Some(s)) => {
                return Err(
                    "VULYK_SECRETS_KEY must be set to a non-default value when auth is required \
                     (VULYK_AUTH_REQUIRED / VULYK_REQUIRE_AUTH). Soft-fallback is only for \
                     local/dev without auth."
                        .into(),
                );
            }
            Some(s) => return Ok(SecretsKey::parse(s)),
        }
    }

    match trimmed {
        Some(s) => Ok(SecretsKey::parse(s)),
        None => {
            tracing::warn!(
                "VULYK_SECRETS_KEY unset; using development key (do not use in production)"
            );
            Ok(SecretsKey {
                key: hash32(DEV_KEY_MATERIAL),
            })
        }
    }
}

fn hash32(input: &[u8]) -> [u8; 32] {
    let digest = Sha256::digest(input);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

pub fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    hex::encode(digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_encrypt_decrypt() {
        let key = SecretsKey::parse("test-passphrase");
        let (ct, nonce) = key.encrypt("sk-secret").unwrap();
        assert_eq!(key.decrypt(&ct, &nonce).unwrap(), "sk-secret");
    }

    #[test]
    fn token_hash_stable() {
        assert_eq!(hash_token("abc"), hash_token("abc"));
        assert_ne!(hash_token("abc"), hash_token("abd"));
    }

    #[test]
    fn soft_fallback_matches_explicit_passphrase() {
        let from_unset = resolve_secrets_key(None, false, false).unwrap();
        let from_explicit = SecretsKey::parse(SOFT_FALLBACK_SECRETS_KEY);
        let (ct, nonce) = from_unset.encrypt("legacy").unwrap();
        assert_eq!(from_explicit.decrypt(&ct, &nonce).unwrap(), "legacy");
    }

    #[test]
    fn refuse_missing_or_soft_fallback_when_auth_required() {
        // Regression #421: previously soft-fell back even with auth required.
        let err = resolve_secrets_key(None, true, false).unwrap_err();
        assert!(err.contains("VULYK_SECRETS_KEY"));
        let err = resolve_secrets_key(Some(SOFT_FALLBACK_SECRETS_KEY), true, false).unwrap_err();
        assert!(err.contains("VULYK_SECRETS_KEY"));
        // Compose local default remains usable with auth (mirrors JWT compose secret).
        assert!(resolve_secrets_key(Some(COMPOSE_DEV_SECRETS_KEY), true, false).is_ok());
    }

    #[test]
    fn refuse_dev_keys_under_production_like() {
        let err = resolve_secrets_key(None, false, true).unwrap_err();
        assert!(err.contains("production"));
        let err = resolve_secrets_key(Some(SOFT_FALLBACK_SECRETS_KEY), false, true).unwrap_err();
        assert!(err.contains("production"));
        let err = resolve_secrets_key(Some(COMPOSE_DEV_SECRETS_KEY), false, true).unwrap_err();
        assert!(err.contains("production"));
        assert!(resolve_secrets_key(Some("operator-real-key"), false, true).is_ok());
    }
}
