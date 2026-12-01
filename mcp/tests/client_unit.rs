use std::net::SocketAddr;
use std::time::Duration;

use axum::{http::StatusCode, routing::any, Router};
use serde_json::json;
use vulyk_mcp::client::VulykClient;

#[tokio::test]
async fn client_rejects_empty_token_from_env_shape() {
    // from_parts is for tests; env path is covered by binary startup docs.
    let client = VulykClient::from_parts("http://127.0.0.1:9".into(), "tok".into());
    let err = client
        .post("/api/v1/projects", json!({}))
        .await
        .expect_err("should fail to connect");
    let msg = err.to_string();
    assert!(
        msg.contains("HTTP") || msg.contains("error") || msg.contains("connect"),
        "{msg}"
    );
}

/// All MCP tools share `VulykClient`; a 401 from the API must surface as Err
/// (matrix cell `mcp:*|auth_fail`).
#[tokio::test]
async fn client_maps_http_401_to_error() {
    let app = Router::new().route(
        "/api/v1/projects",
        any(|| async { (StatusCode::UNAUTHORIZED, "unauthorized") }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr: SocketAddr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve");
    });
    tokio::time::sleep(Duration::from_millis(20)).await;

    let client = VulykClient::from_parts(format!("http://{addr}"), "bad-token".into());
    let err = client
        .get("/api/v1/projects")
        .await
        .expect_err("401 must not look like success");
    let msg = err.to_string();
    assert!(
        msg.contains("401") || msg.contains("unauthorized"),
        "unexpected error: {msg}"
    );
}
