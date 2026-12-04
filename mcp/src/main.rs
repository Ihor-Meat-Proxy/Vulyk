//! Vulyk MCP server (W10) — stdio and streamable HTTP transports.

use anyhow::{anyhow, Result};
use axum::{
    body::Body,
    extract::Request,
    http::{header, StatusCode},
    middleware::{self, Next},
    response::Response,
    Router,
};
use rmcp::{
    transport::{
        stdio,
        streamable_http_server::{session::local::LocalSessionManager, StreamableHttpService},
    },
    ServiceExt,
};
use tracing_subscriber::EnvFilter;
use vulyk_mcp::client::VulykClient;
use vulyk_mcp::http_bind::{inbound_secret_matches, validate_http_bind};
use vulyk_mcp::server::VulykMcp;

#[tokio::main]
async fn main() -> Result<()> {
    let transport = std::env::args()
        .nth(1)
        .or_else(|| std::env::var("VULYK_MCP_TRANSPORT").ok())
        .unwrap_or_else(|| "stdio".into());

    // stdio: logs must go to stderr so they don't corrupt the protocol stream.
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "vulyk_mcp=info".into()),
        )
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    let client = VulykClient::from_env()?;
    tracing::info!("Vulyk MCP starting (transport={transport})");

    match transport.as_str() {
        "stdio" => run_stdio(client).await,
        "http" | "streamable-http" | "sse" => run_http(client).await,
        other => Err(anyhow!("unknown transport '{other}' (use stdio or http)")),
    }
}

async fn run_stdio(client: VulykClient) -> Result<()> {
    let server = VulykMcp::new(client);
    let service = server.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}

async fn run_http(client: VulykClient) -> Result<()> {
    let bind = std::env::var("VULYK_MCP_BIND").unwrap_or_else(|_| "127.0.0.1:8090".into());
    let inbound_secret = std::env::var("VULYK_MCP_HTTP_SECRET")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    validate_http_bind(&bind, inbound_secret.as_deref()).map_err(|e| anyhow!(e))?;

    let service = StreamableHttpService::new(
        move || Ok(VulykMcp::new(client.clone())),
        LocalSessionManager::default().into(),
        Default::default(),
    );
    let mut router = Router::new().nest_service("/mcp", service);
    if let Some(secret) = inbound_secret.clone() {
        router = router.layer(middleware::from_fn(move |req: Request, next: Next| {
            let secret = secret.clone();
            async move { require_inbound_secret(secret, req, next).await }
        }));
        tracing::info!("MCP HTTP inbound auth enabled (VULYK_MCP_HTTP_SECRET)");
    }
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    tracing::info!("Vulyk MCP HTTP at http://{bind}/mcp");
    axum::serve(listener, router).await?;
    Ok(())
}

async fn require_inbound_secret(secret: String, req: Request, next: Next) -> Response {
    let provided = req
        .headers()
        .get("x-vulyk-mcp-secret")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .or_else(|| {
            req.headers()
                .get(header::AUTHORIZATION)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.strip_prefix("Bearer "))
                .map(|s| s.to_string())
        });
    if inbound_secret_matches(&secret, provided.as_deref()) {
        return next.run(req).await;
    }
    Response::builder()
        .status(StatusCode::UNAUTHORIZED)
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(Body::from(
            "unauthorized: provide X-Vulyk-Mcp-Secret or Authorization: Bearer <VULYK_MCP_HTTP_SECRET>",
        ))
        .unwrap_or_else(|_| Response::new(Body::empty()))
}
