//! Multipart import upload + negative coverage for preview/run (Part of #441).

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::json;
use tower::ServiceExt;
use vulyk_api::api_coverage_matrix::credit_status;
use vulyk_api::auth::{AuthConfig, LoginThrottle, PasswordPolicy};
use vulyk_api::crypto::SecretsKey;
use vulyk_api::limits::MAX_UPLOAD_BYTES;
use vulyk_api::routes::{app_router, AppState};

fn test_state(pool: sqlx::PgPool) -> AppState {
    AppState {
        pool,
        secrets: SecretsKey::parse("imports-upload-test-secrets-key"),
        auth: AuthConfig {
            required: true,
            jwt_secret: "imports-upload-test-jwt-secret".into(),
            jwt_ttl_hours: 1,
            session_ttl_hours: 1,
        },
        login_throttle: LoginThrottle::new(),
        password_policy: PasswordPolicy::from_env(),
    }
}

async fn connect_pool() -> Option<sqlx::PgPool> {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping imports_upload: DATABASE_URL not set");
        return None;
    };
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect imports_upload database");
    vulyk_api::db::migrate(&pool)
        .await
        .expect("migrate imports_upload database");
    Some(pool)
}

async fn insert_admin_token(pool: &sqlx::PgPool) -> String {
    let email = format!(
        "imports-upload+{}@example.com",
        uuid::Uuid::new_v4().simple()
    );
    let password = format!("upl-{}", uuid::Uuid::new_v4());
    let user_id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO users (
               email, display_name, password_hash, is_system_admin, must_change_password
           ) VALUES ($1, 'Imports Upload Admin', $2, TRUE, FALSE)
           RETURNING id"#,
    )
    .bind(&email)
    .bind(vulyk_api::auth::hash_password(&password).expect("hash password"))
    .fetch_one(pool)
    .await
    .expect("insert imports upload admin");
    vulyk_api::auth::issue_jwt(user_id, &email, true, "imports-upload-test-jwt-secret", 1)
        .expect("issue imports upload JWT")
}

async fn create_project(app: &axum::Router, token: &str) -> uuid::Uuid {
    let suffix = uuid::Uuid::new_v4().simple().to_string();
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/projects")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&json!({
                        "name": format!("Import Upload {suffix}"),
                        "key": format!("IU{}", &suffix[..8]),
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("create project");
    assert_eq!(resp.status(), StatusCode::OK);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    uuid::Uuid::parse_str(value["id"].as_str().unwrap()).unwrap()
}

fn json_request(method: Method, uri: &str, token: &str, body: serde_json::Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&body).unwrap()))
        .unwrap()
}

fn multipart_request(
    method: Method,
    uri: &str,
    token: &str,
    fields: &[(&str, Option<&str>, &[u8])],
) -> Request<Body> {
    let boundary = "----VulykImportBoundary";
    let mut body = Vec::new();
    for (name, filename, data) in fields {
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        if let Some(filename) = filename {
            body.extend_from_slice(
                format!(
                    "Content-Disposition: form-data; name=\"{name}\"; filename=\"{filename}\"\r\n\
                     Content-Type: application/octet-stream\r\n\r\n"
                )
                .as_bytes(),
            );
        } else {
            body.extend_from_slice(
                format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes(),
            );
        }
        body.extend_from_slice(data);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());

    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))
        .unwrap()
}

#[tokio::test]
async fn list_importers_exposes_upload_metadata() {
    let Some(pool) = connect_pool().await else {
        return;
    };
    let token = insert_admin_token(&pool).await;
    let app = app_router(test_state(pool));
    let resp = app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/v1/importers")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let list: Vec<serde_json::Value> = serde_json::from_slice(&body).unwrap();
    let csv = list
        .iter()
        .find(|i| i["id"] == "csv")
        .expect("csv importer");
    assert!(csv["max_bytes"].as_u64().unwrap() >= MAX_UPLOAD_BYTES as u64);
    assert!(csv["accepted_extensions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e == "csv"));
    let gherkin = list
        .iter()
        .find(|i| i["id"] == "gherkin")
        .expect("gherkin importer");
    // Single .feature only — zip multi-file not implemented.
    assert_eq!(gherkin["multi_file"], false);
    assert!(gherkin["accepted_extensions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e == "feature"));
}

#[tokio::test]
async fn multipart_preview_and_import_csv() {
    let Some(pool) = connect_pool().await else {
        return;
    };
    let token = insert_admin_token(&pool).await;
    let app = app_router(test_state(pool));
    let project_id = create_project(&app, &token).await;
    let csv = include_bytes!("fixtures/importers/generic.csv");

    let preview = app
        .clone()
        .oneshot(multipart_request(
            Method::POST,
            &format!("/api/v1/projects/{project_id}/imports:preview"),
            &token,
            &[
                ("importer_id", None, b"csv"),
                ("format", None, b"csv"),
                ("file", Some("generic.csv"), csv),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(preview.status(), StatusCode::OK);
    credit_status(
        "POST /api/v1/projects/{project_id}/imports:preview",
        200,
        "imports_upload::multipart_preview",
    );
    let preview_body = preview.into_body().collect().await.unwrap().to_bytes();
    let preview_json: serde_json::Value = serde_json::from_slice(&preview_body).unwrap();
    assert_eq!(preview_json["total"], 2);

    let run = app
        .clone()
        .oneshot(multipart_request(
            Method::POST,
            &format!("/api/v1/projects/{project_id}/imports"),
            &token,
            &[
                ("importer_id", None, b"csv"),
                ("file", Some("generic.csv"), csv),
                ("dry_run", None, b"false"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(run.status(), StatusCode::OK);
    credit_status(
        "POST /api/v1/projects/{project_id}/imports",
        200,
        "imports_upload::multipart_import",
    );
    let run_body = run.into_body().collect().await.unwrap().to_bytes();
    let run_json: serde_json::Value = serde_json::from_slice(&run_body).unwrap();
    assert_eq!(run_json["created_cases"], 2);
}

#[tokio::test]
async fn import_negatives_credit_413_415_422_400() {
    let Some(pool) = connect_pool().await else {
        return;
    };
    let token = insert_admin_token(&pool).await;
    let app = app_router(test_state(pool));
    let project_id = create_project(&app, &token).await;
    let preview = format!("/api/v1/projects/{project_id}/imports:preview");
    let run = format!("/api/v1/projects/{project_id}/imports");

    // 400 — empty content
    let empty = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            &preview,
            &token,
            json!({
                "importer_id": "csv",
                "format": "csv",
                "content": ""
            }),
        ))
        .await
        .unwrap();
    assert_eq!(empty.status(), StatusCode::BAD_REQUEST);
    credit_status(
        "POST /api/v1/projects/{project_id}/imports:preview",
        400,
        "imports_upload::empty_content",
    );

    let empty_run = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            &run,
            &token,
            json!({
                "importer_id": "csv",
                "format": "csv",
                "content": "",
                "dry_run": true
            }),
        ))
        .await
        .unwrap();
    assert_eq!(empty_run.status(), StatusCode::BAD_REQUEST);
    credit_status(
        "POST /api/v1/projects/{project_id}/imports",
        400,
        "imports_upload::empty_content_run",
    );

    // 422 — wrong JSON types
    let unprocessable = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            &preview,
            &token,
            json!({
                "importer_id": 12,
                "format": "csv",
                "content": "a,b\n1,2\n"
            }),
        ))
        .await
        .unwrap();
    assert_eq!(unprocessable.status(), StatusCode::UNPROCESSABLE_ENTITY);
    credit_status(
        "POST /api/v1/projects/{project_id}/imports:preview",
        422,
        "imports_upload::unprocessable_preview",
    );

    let unprocessable_run = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            &run,
            &token,
            json!({
                "importer_id": true,
                "format": "csv",
                "content": "a,b\n1,2\n",
                "dry_run": true
            }),
        ))
        .await
        .unwrap();
    assert_eq!(unprocessable_run.status(), StatusCode::UNPROCESSABLE_ENTITY);
    credit_status(
        "POST /api/v1/projects/{project_id}/imports",
        422,
        "imports_upload::unprocessable_run",
    );

    // 415 — wrong Content-Type
    let wrong_ct = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(&preview)
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "text/plain")
                .body(Body::from("key,title\nA,B\n"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(wrong_ct.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    credit_status(
        "POST /api/v1/projects/{project_id}/imports:preview",
        415,
        "imports_upload::wrong_content_type",
    );

    let wrong_ct_run = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(&run)
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "text/plain")
                .body(Body::from("key,title\nA,B\n"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(wrong_ct_run.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    credit_status(
        "POST /api/v1/projects/{project_id}/imports",
        415,
        "imports_upload::wrong_content_type_run",
    );

    // 415 — extension / format mismatch
    let mismatch = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            &preview,
            &token,
            json!({
                "importer_id": "csv",
                "format": "csv",
                "filename": "cases.xml",
                "content": "key,title\nA,B\n"
            }),
        ))
        .await
        .unwrap();
    assert_eq!(mismatch.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    credit_status(
        "POST /api/v1/projects/{project_id}/imports:preview",
        415,
        "imports_upload::extension_mismatch",
    );

    // 413 — oversized content field
    let huge = "x".repeat(MAX_UPLOAD_BYTES + 1);
    let oversized = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            &preview,
            &token,
            json!({
                "importer_id": "csv",
                "format": "csv",
                "content": huge
            }),
        ))
        .await
        .unwrap();
    assert_eq!(oversized.status(), StatusCode::PAYLOAD_TOO_LARGE);
    credit_status(
        "POST /api/v1/projects/{project_id}/imports:preview",
        413,
        "imports_upload::oversized_preview",
    );

    let huge_run = "y".repeat(MAX_UPLOAD_BYTES + 1);
    let oversized_run = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            &run,
            &token,
            json!({
                "importer_id": "csv",
                "format": "csv",
                "content": huge_run,
                "dry_run": true
            }),
        ))
        .await
        .unwrap();
    assert_eq!(oversized_run.status(), StatusCode::PAYLOAD_TOO_LARGE);
    credit_status(
        "POST /api/v1/projects/{project_id}/imports",
        413,
        "imports_upload::oversized_run",
    );
}
