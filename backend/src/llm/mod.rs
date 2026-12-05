//! LLM provider abstraction (workstream W9).
//!
//! Adapters call remote APIs; generated content is returned to callers for
//! review — this module does not persist cases or code on its own.

pub mod providers;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    Ollama,
    OpenaiCompatible,
    Openrouter,
    Anthropic,
    Gemini,
    Openai,
    Xai,
    Mock,
}

impl ProviderKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ollama => "ollama",
            Self::OpenaiCompatible => "openai_compatible",
            Self::Openrouter => "openrouter",
            Self::Anthropic => "anthropic",
            Self::Gemini => "gemini",
            Self::Openai => "openai",
            Self::Xai => "xai",
            Self::Mock => "mock",
        }
    }

    pub fn parse(s: &str) -> AppResult<Self> {
        match s {
            "ollama" => Ok(Self::Ollama),
            "openai_compatible" | "unsloth" => Ok(Self::OpenaiCompatible),
            "openrouter" => Ok(Self::Openrouter),
            "anthropic" => Ok(Self::Anthropic),
            "gemini" | "google" => Ok(Self::Gemini),
            "openai" => Ok(Self::Openai),
            "xai" | "grok" => Ok(Self::Xai),
            "mock" => Ok(Self::Mock),
            other => Err(AppError::BadRequest(format!(
                "unknown LLM provider: {other}"
            ))),
        }
    }

    pub fn default_base_url(self) -> Option<&'static str> {
        match self {
            Self::Ollama => Some("http://127.0.0.1:11434"),
            Self::OpenaiCompatible => Some("http://127.0.0.1:8000/v1"),
            Self::Openrouter => Some("https://openrouter.ai/api/v1"),
            Self::Anthropic => Some("https://api.anthropic.com"),
            Self::Gemini => Some("https://generativelanguage.googleapis.com/v1beta"),
            Self::Openai => Some("https://api.openai.com/v1"),
            Self::Xai => Some("https://api.x.ai/v1"),
            Self::Mock => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct LlmRequest {
    pub system: String,
    pub user: String,
    pub max_tokens: u32,
}

#[derive(Debug, Clone)]
pub struct LlmResponse {
    pub text: String,
    pub provider: String,
    pub model: String,
}

#[derive(Debug, Clone)]
pub struct ProviderConfig {
    pub kind: ProviderKind,
    pub base_url: Option<String>,
    pub model: String,
    pub api_key: Option<String>,
}

#[async_trait]
pub trait LlmProvider: Send + Sync {
    fn id(&self) -> &'static str;
    async fn complete(&self, req: LlmRequest) -> AppResult<LlmResponse>;
}

pub fn build_provider(cfg: &ProviderConfig) -> AppResult<Box<dyn LlmProvider>> {
    providers::build(cfg)
}

/// Strip prompt scaffolding / markdown headers from LLM-generated case titles.
///
/// Real and mock providers may echo `## Requirements (free text)` (or similar
/// section headers from the assembled prompt) into draft titles. Also strips a
/// leading `Verify:` prefix when it is only scaffolding in front of markdown.
pub fn sanitize_generated_title(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    if s.is_empty() {
        return "Untitled".into();
    }

    // Drop "Verify:" when the remainder is a markdown header (scaffolding leak).
    if let Some(rest) = s
        .strip_prefix("Verify:")
        .or_else(|| s.strip_prefix("verify:"))
    {
        let rest = rest.trim_start();
        if rest.starts_with('#') {
            s = rest.to_string();
        }
    }

    // Strip leading ATX markdown header marks (# … ######).
    if s.starts_with('#') {
        s = s.trim_start_matches('#').trim_start().to_string();
    }

    let collapsed: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        "Untitled".into()
    } else {
        collapsed
    }
}

/// First non-empty, non-markdown-header line from a user prompt (for mock titles).
pub fn title_hint_from_prompt(user: &str) -> &str {
    user.lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#'))
        .unwrap_or("Generated requirement")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_strips_verify_plus_markdown_header() {
        assert_eq!(
            sanitize_generated_title("Verify: ## Requirements (free text)"),
            "Requirements (free text)"
        );
    }

    #[test]
    fn sanitize_strips_leading_header_only() {
        assert_eq!(
            sanitize_generated_title("## Requirements (free text)"),
            "Requirements (free text)"
        );
    }

    #[test]
    fn sanitize_keeps_verify_when_not_markdown() {
        assert_eq!(
            sanitize_generated_title("Verify: Users can reset passwords"),
            "Verify: Users can reset passwords"
        );
    }

    #[test]
    fn sanitize_collapses_whitespace() {
        assert_eq!(
            sanitize_generated_title("  Verify:   ##   Foo   bar  "),
            "Foo bar"
        );
    }

    #[test]
    fn sanitize_empty_becomes_untitled() {
        assert_eq!(sanitize_generated_title("   "), "Untitled");
        assert_eq!(sanitize_generated_title("###"), "Untitled");
    }

    #[test]
    fn title_hint_skips_markdown_headers() {
        let prompt = "## Requirements (free text)\nUsers can reset passwords via email\n";
        assert_eq!(
            title_hint_from_prompt(prompt),
            "Users can reset passwords via email"
        );
    }

    #[test]
    fn title_hint_falls_back_when_only_headers() {
        assert_eq!(
            title_hint_from_prompt("## Requirements (free text)\n"),
            "Generated requirement"
        );
    }
}
