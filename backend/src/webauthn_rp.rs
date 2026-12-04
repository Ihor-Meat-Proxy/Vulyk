//! WebAuthn relying-party configuration for passkeys (Part of #458).
//!
//! Defaults derive from `VULYK_BASE_URL` / instance `base_url` so self-hosted
//! installs work without new required env keys. Optional overrides:
//! `VULYK_WEBAUTHN_RP_ID`, `VULYK_WEBAUTHN_RP_ORIGIN`, `VULYK_WEBAUTHN_RP_NAME`.

use url::Url;
use webauthn_rs::prelude::*;

use crate::error::{AppError, AppResult};

const DEFAULT_RP_NAME: &str = "Vulyk";

#[derive(Debug, Clone)]
pub struct WebauthnRpConfig {
    pub rp_id: String,
    pub rp_origin: Url,
    pub rp_name: String,
}

impl WebauthnRpConfig {
    /// Resolve RP ID / origin / name from env + optional instance base URL.
    pub fn resolve(
        instance_base_url: Option<&str>,
        instance_name: Option<&str>,
    ) -> AppResult<Self> {
        let base = std::env::var("VULYK_WEBAUTHN_RP_ORIGIN")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| {
                std::env::var("VULYK_BASE_URL")
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
            })
            .or_else(|| {
                instance_base_url
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
            })
            .unwrap_or_else(|| "http://localhost:8080".into());

        let rp_origin = origin_url(&base)?;

        let rp_id = std::env::var("VULYK_WEBAUTHN_RP_ID")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| rp_id_from_origin(&rp_origin));

        if rp_id.is_empty() || rp_id.contains('/') || rp_id.contains(':') && rp_id != "localhost" {
            // Allow host:port only for localhost variants via host() already stripped.
            if rp_id.contains('/') {
                return Err(AppError::Internal(format!(
                    "invalid WebAuthn RP ID '{rp_id}' (must be a hostname, e.g. app.example.com)"
                )));
            }
        }

        let rp_name = std::env::var("VULYK_WEBAUTHN_RP_NAME")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| {
                instance_name
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
            })
            .or_else(|| {
                std::env::var("VULYK_INSTANCE_NAME")
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
            })
            .unwrap_or_else(|| DEFAULT_RP_NAME.into());

        Ok(Self {
            rp_id,
            rp_origin,
            rp_name,
        })
    }

    pub fn build(&self) -> AppResult<Webauthn> {
        let mut builder = WebauthnBuilder::new(&self.rp_id, &self.rp_origin)
            .map_err(|e| AppError::Internal(format!("WebAuthn RP config: {e}")))?;
        builder = builder.rp_name(&self.rp_name);

        // Allow extra browser origins from CORS (e.g. Vite on :5173) when host matches RP ID.
        if let Ok(raw) = std::env::var("VULYK_CORS_ORIGINS") {
            for part in raw.split(',') {
                let part = part.trim();
                if part.is_empty() {
                    continue;
                }
                if let Ok(url) = Url::parse(part) {
                    if url.host_str() == Some(self.rp_id.as_str())
                        || (self.rp_id == "localhost"
                            && matches!(url.host_str(), Some("localhost" | "127.0.0.1")))
                    {
                        builder = builder.append_allowed_origin(&url);
                    }
                }
            }
        }

        builder
            .build()
            .map_err(|e| AppError::Internal(format!("WebAuthn build: {e}")))
    }
}

fn origin_url(base: &str) -> AppResult<Url> {
    let trimmed = base.trim().trim_end_matches('/');
    let parsed = Url::parse(trimmed)
        .map_err(|e| AppError::Internal(format!("invalid WebAuthn origin URL '{trimmed}': {e}")))?;
    let origin = parsed.origin().ascii_serialization();
    Url::parse(&origin)
        .map_err(|e| AppError::Internal(format!("invalid WebAuthn origin '{origin}': {e}")))
}

fn rp_id_from_origin(origin: &Url) -> String {
    match origin.host_str() {
        Some("127.0.0.1") | Some("::1") => "localhost".into(),
        Some(host) => host.to_string(),
        None => "localhost".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rp_id_maps_loopback_to_localhost() {
        let origin = Url::parse("http://127.0.0.1:8080").unwrap();
        assert_eq!(rp_id_from_origin(&origin), "localhost");
        let origin = Url::parse("http://localhost:5173").unwrap();
        assert_eq!(rp_id_from_origin(&origin), "localhost");
    }

    #[test]
    fn origin_strips_path() {
        let u = origin_url("https://app.example.com/api/v1").unwrap();
        assert_eq!(u.as_str(), "https://app.example.com/");
    }
}
