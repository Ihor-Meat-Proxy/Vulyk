//! Full API operation inventory, router drift, and generic error-contract tests.
//!
//! These tests intentionally need no database for route parity and the 401 /
//! malformed-payload sweeps.  The random-id 404 sweep runs when `DATABASE_URL`
//! is available (as it is in CI).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Duration;

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use http_body_util::BodyExt;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use vulyk_api::api_coverage::{
    build_report, default_manifest_path, load_manifest, manifest_errors, openapi_operations,
    parity_errors, report_markdown, ApiOperation,
};
use vulyk_api::api_coverage_matrix::{
    credit_auth, credit_status, credits_jsonl_path, default_baseline_path,
    default_mcp_manifest_path, default_static_credits_path, evaluate_matrix, load_baseline,
    load_jsonl_credits, load_static_credits, matrix_markdown, mcp_tool_names_from_manifest,
    merge_credits, required_api_cells, required_mcp_cells,
};
use vulyk_api::auth::{AuthConfig, LoginThrottle, PasswordPolicy};
use vulyk_api::crypto::SecretsKey;
use vulyk_api::routes::{app_router, AppState};

const MISSING_ROUTE_STATUS: StatusCode = StatusCode::IM_A_TEAPOT;
const TEST_DATABASE_URL: &str = "postgres://vulyk:vulyk@127.0.0.1:9/vulyk";

fn test_state(pool: sqlx::PgPool, auth_required: bool) -> AppState {
    AppState {
        pool,
        secrets: SecretsKey::parse("api-coverage-test-secrets-key"),
        auth: AuthConfig {
            required: auth_required,
            jwt_secret: "api-coverage-test-jwt-secret".into(),
            jwt_ttl_hours: 1,
            session_ttl_hours: 1,
        },
        login_throttle: LoginThrottle::new(),
        password_policy: PasswordPolicy::from_env(),
    }
}

fn lazy_pool() -> sqlx::PgPool {
    PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(50))
        .max_connections(1)
        .connect_lazy(TEST_DATABASE_URL)
        .expect("lazy test pool")
}

fn concrete_path(template: &str) -> String {
    let mut concrete = String::with_capacity(template.len() + 32);
    let mut remaining = template;
    while let Some(start) = remaining.find('{') {
        concrete.push_str(&remaining[..start]);
        let after = &remaining[start + 1..];
        let end = after.find('}').expect("balanced OpenAPI path template");
        let name = &after[..end];
        let value = match name {
            "version" => "1",
            "key" => "missing-key",
            _ => "00000000-0000-4000-8000-000000000001",
        };
        concrete.push_str(value);
        remaining = &after[end + 1..];
    }
    concrete.push_str(remaining);
    concrete
}

fn request_for(
    operation: &ApiOperation,
    malformed_json: bool,
    bearer_token: Option<&str>,
) -> Request<Body> {
    let mut builder = Request::builder()
        .method(
            Method::from_bytes(operation.method.as_bytes()).expect("OpenAPI method is valid HTTP"),
        )
        .uri(concrete_path(&operation.path));
    if let Some(token) = bearer_token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let body = if malformed_json {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
        Body::from("{")
    } else {
        Body::empty()
    };
    builder.body(body).expect("coverage request")
}

fn inventory() -> (Vec<ApiOperation>, vulyk_api::api_coverage::CoverageManifest) {
    let operations = openapi_operations().expect("enumerate ApiDoc::openapi operations");
    let manifest = load_manifest(&default_manifest_path()).expect("load API coverage manifest");
    let errors = manifest_errors(&operations, &manifest);
    assert!(
        errors.is_empty(),
        "invalid API coverage manifest:\n{}",
        errors.join("\n")
    );
    (operations, manifest)
}

async fn insert_admin_token(pool: &sqlx::PgPool) -> String {
    let email = format!("api-coverage+{}@example.com", uuid::Uuid::new_v4().simple());
    // Password is never used for login in this suite (JWT is minted directly);
    // generate a unique value so CodeQL does not flag a hard-coded credential.
    let password = format!("cov-{}", uuid::Uuid::new_v4());
    let user_id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO users (
               email, display_name, password_hash, is_system_admin, must_change_password
           ) VALUES ($1, 'API Coverage Admin', $2, TRUE, FALSE)
           RETURNING id"#,
    )
    .bind(&email)
    .bind(vulyk_api::auth::hash_password(&password).expect("hash password"))
    .fetch_one(pool)
    .await
    .expect("insert API coverage admin");
    // Must match AppState.auth.jwt_secret in test_state().
    vulyk_api::auth::issue_jwt(user_id, &email, true, "api-coverage-test-jwt-secret", 1)
        .expect("issue API coverage JWT")
}

fn path_param_names(template: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut remaining = template;
    while let Some(start) = remaining.find('{') {
        let after = &remaining[start + 1..];
        let end = after.find('}').expect("balanced OpenAPI path template");
        names.push(&after[..end]);
        remaining = &after[end + 1..];
    }
    names
}

fn replace_path_param(template: &str, name: &str, value: &str) -> String {
    template.replace(&format!("{{{name}}}"), value)
}

async fn read_json(response: axum::response::Response) -> serde_json::Value {
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("collect body")
        .to_bytes();
    serde_json::from_slice(&bytes).unwrap_or_else(|error| {
        panic!(
            "expected JSON body ({error}): {}",
            String::from_utf8_lossy(&bytes)
        )
    })
}

fn json_request(
    method: Method,
    uri: impl AsRef<str>,
    token: &str,
    body: Option<serde_json::Value>,
) -> Request<Body> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri.as_ref())
        .header(header::AUTHORIZATION, format!("Bearer {token}"));
    let body = if let Some(value) = body {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
        Body::from(serde_json::to_vec(&value).expect("serialize JSON body"))
    } else {
        Body::empty()
    };
    builder.body(body).expect("coverage JSON request")
}

#[tokio::test]
async fn every_openapi_operation_is_registered_and_protected_as_declared() {
    let drift = parity_errors().expect("compare Axum and OpenAPI inventories");
    assert!(
        drift.is_empty(),
        "Axum/OpenAPI route drift:\n{}",
        drift.join("\n")
    );

    let (operations, manifest) = inventory();
    assert!(
        !operations.is_empty(),
        "OpenAPI operation inventory is empty"
    );
    let public = manifest
        .public_operations
        .keys()
        .cloned()
        .collect::<BTreeSet<_>>();
    let app = app_router(test_state(lazy_pool(), true))
        .fallback(|| async { (MISSING_ROUTE_STATUS, "API coverage missing-route sentinel") });
    let mut observed = BTreeMap::new();
    let mut failures = Vec::new();

    for operation in &operations {
        let key = operation.key();
        let response = app
            .clone()
            .oneshot(request_for(operation, operation.has_request_body, None))
            .await
            .unwrap_or_else(|error| panic!("{key}: router request failed: {error}"));
        let status = response.status();
        observed.insert(key.clone(), status.as_u16());
        if status == MISSING_ROUTE_STATUS || status == StatusCode::METHOD_NOT_ALLOWED {
            failures.push(format!("{key}: route dispatch returned {status}"));
            continue;
        }
        if !public.contains(&key) {
            if status == StatusCode::UNAUTHORIZED {
                credit_auth(&key, "api_coverage::unauthenticated_sweep");
                credit_status(&key, 401, "api_coverage::unauthenticated_sweep");
            } else {
                let body = response
                    .into_body()
                    .collect()
                    .await
                    .map(|body| String::from_utf8_lossy(&body.to_bytes()).into_owned())
                    .unwrap_or_default();
                failures.push(format!(
                    "{key}: protected operation returned {status}, expected 401; body={body}"
                ));
            }
        } else {
            credit_status(&key, status.as_u16(), "api_coverage::public_dispatch_sweep");
        }
    }
    assert!(
        failures.is_empty(),
        "API runtime coverage failures:\n{}",
        failures.join("\n")
    );

    let mut report = build_report(&operations, &manifest);
    for item in &mut report.operations {
        item.observed_runtime_status = observed
            .get(&format!("{} {}", item.method, item.path))
            .copied();
    }
    let missing_success = operations
        .iter()
        .filter(|operation| operation.success_statuses.is_empty())
        .map(ApiOperation::key)
        .collect::<Vec<_>>();
    assert!(
        missing_success.is_empty(),
        "every operation must document at least one 2xx/3xx response; missing: {}",
        missing_success.join(", ")
    );

    if let Ok(output_dir) = std::env::var("API_COVERAGE_OUTPUT_DIR") {
        let output_dir = PathBuf::from(output_dir);
        std::fs::create_dir_all(&output_dir).expect("create API coverage output directory");
        let json = serde_json::to_vec_pretty(&report).expect("serialize API coverage report");
        std::fs::write(output_dir.join("api-coverage-report.json"), json)
            .expect("write JSON API coverage report");
        std::fs::write(
            output_dir.join("api-coverage-summary.md"),
            report_markdown(&report),
        )
        .expect("write Markdown API coverage summary");
    }
}

#[tokio::test]
async fn writes_matrix_coverage_report() {
    let Ok(output_dir) = std::env::var("API_COVERAGE_OUTPUT_DIR") else {
        eprintln!("skipping matrix report: API_COVERAGE_OUTPUT_DIR not set");
        return;
    };
    let output_dir = PathBuf::from(output_dir);
    std::fs::create_dir_all(&output_dir).expect("create API coverage output directory");

    let (operations, manifest) = inventory();
    let mut required = required_api_cells(&operations, &manifest);
    let tools = mcp_tool_names_from_manifest(&default_mcp_manifest_path())
        .expect("load MCP tool names for matrix");
    required.extend(required_mcp_cells(&tools));

    let runtime = load_jsonl_credits(&credits_jsonl_path(&output_dir));
    let static_credits =
        load_static_credits(&default_static_credits_path()).expect("load static matrix credits");
    let credits = merge_credits(runtime, static_credits);

    // When SEED_API_COVERAGE_BASELINE=1, rewrite baseline to uncovered cells.
    if std::env::var("SEED_API_COVERAGE_BASELINE").ok().as_deref() == Some("1") {
        let credited: std::collections::BTreeSet<_> = credits.keys().cloned().collect();
        let mut cells = std::collections::BTreeMap::new();
        for cell in &required {
            if !credited.contains(&cell.id) {
                cells.insert(
                    cell.id.clone(),
                    format!("await focused credit ({})", cell.kind),
                );
            }
        }
        let seeded = vulyk_api::api_coverage_matrix::MatrixBaseline {
            schema_version: 1,
            generated_note: "Uncovered matrix cells temporarily allowed. Delete entries when credits land; never grow without shrinking elsewhere in the same PR.".into(),
            cells,
        };
        let path = default_baseline_path();
        let json = serde_json::to_vec_pretty(&seeded).expect("serialize seeded baseline");
        std::fs::write(&path, json).expect("write seeded baseline");
        eprintln!(
            "seeded {} baseline cells at {}",
            seeded.cells.len(),
            path.display()
        );
    }

    let baseline = load_baseline(&default_baseline_path()).expect("load matrix baseline");
    match evaluate_matrix(&required, &credits, &baseline) {
        Ok(matrix) => {
            let json = serde_json::to_vec_pretty(&matrix).expect("serialize matrix report");
            std::fs::write(output_dir.join("matrix-report.json"), json)
                .expect("write matrix report");
            std::fs::write(
                output_dir.join("matrix-summary.md"),
                matrix_markdown(&matrix),
            )
            .expect("write matrix summary");
        }
        Err(errors) => {
            panic!(
                "API/MCP coverage matrix baseline hygiene failed:\n{}",
                errors.join("\n")
            );
        }
    }
}

#[tokio::test]
async fn every_json_operation_rejects_malformed_payload() {
    let (operations, manifest) = inventory();
    let public = manifest
        .public_operations
        .keys()
        .cloned()
        .collect::<BTreeSet<_>>();
    let app = app_router(test_state(lazy_pool(), false))
        .fallback(|| async { (MISSING_ROUTE_STATUS, "API coverage missing-route sentinel") });
    let mut failures = Vec::new();

    for operation in operations
        .iter()
        .filter(|operation| operation.has_request_body && public.contains(&operation.key()))
    {
        let key = operation.key();
        let response = app
            .clone()
            .oneshot(request_for(operation, true, None))
            .await
            .unwrap_or_else(|error| panic!("{key}: router request failed: {error}"));
        let status = response.status();
        if status == MISSING_ROUTE_STATUS || status == StatusCode::METHOD_NOT_ALLOWED {
            failures.push(format!("{key}: route dispatch returned {status}"));
        } else if !matches!(
            status,
            StatusCode::BAD_REQUEST
                | StatusCode::UNPROCESSABLE_ENTITY
                | StatusCode::UNSUPPORTED_MEDIA_TYPE
                | StatusCode::UNAUTHORIZED
        ) {
            // Raw webhook bodies parse JSON in the handler after a DB lookup in
            // some variants. Their provider-auth behavior is covered by the
            // public-operation manifest and endpoint-specific suites.
            if !public.contains(&key) || !operation.path.contains("/webhooks/") {
                failures.push(format!(
                    "{key}: malformed JSON returned {status}, expected 400/415/422"
                ));
            }
        } else {
            credit_status(
                &key,
                status.as_u16(),
                "api_coverage::public_malformed_json_sweep",
            );
        }
    }
    assert!(
        failures.is_empty(),
        "malformed-payload coverage failures:\n{}",
        failures.join("\n")
    );
}

#[tokio::test]
async fn authenticated_json_operations_reject_malformed_payload() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping authenticated malformed-payload sweep: DATABASE_URL not set");
        return;
    };
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect API coverage database");
    vulyk_api::db::migrate(&pool)
        .await
        .expect("migrate API coverage database");
    let token = insert_admin_token(&pool).await;
    let (operations, manifest) = inventory();
    let app = app_router(test_state(pool, true))
        .fallback(|| async { (MISSING_ROUTE_STATUS, "API coverage missing-route sentinel") });
    let mut failures = Vec::new();

    for operation in operations
        .iter()
        .filter(|operation| operation.has_request_body)
    {
        let key = operation.key();
        if manifest.validation_not_applicable.contains_key(&key) {
            continue;
        }
        let response = app
            .clone()
            .oneshot(request_for(operation, true, Some(&token)))
            .await
            .unwrap_or_else(|error| panic!("{key}: router request failed: {error}"));
        let status = response.status();
        // Path-parameter lookups may 404 before the body is parsed when the
        // resource does not exist (random UUIDs in this sweep).
        let path_miss_ok = operation.has_path_parameters && status == StatusCode::NOT_FOUND;
        if !path_miss_ok
            && !matches!(
                status,
                StatusCode::BAD_REQUEST
                    | StatusCode::UNPROCESSABLE_ENTITY
                    | StatusCode::UNSUPPORTED_MEDIA_TYPE
                    | StatusCode::UNAUTHORIZED
            )
        {
            failures.push(format!(
                "{key}: authenticated malformed JSON returned {status}, expected 400/401/404/415/422"
            ));
        } else {
            credit_status(
                &key,
                status.as_u16(),
                "api_coverage::authenticated_malformed_json_sweep",
            );
        }
    }
    assert!(
        failures.is_empty(),
        "authenticated malformed-payload coverage failures:\n{}",
        failures.join("\n")
    );
}

#[tokio::test]
async fn authenticated_collection_gets_return_success() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping authenticated collection GET success sweep: DATABASE_URL not set");
        return;
    };
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect API coverage database");
    vulyk_api::db::migrate(&pool)
        .await
        .expect("migrate API coverage database");
    let token = insert_admin_token(&pool).await;
    let (operations, manifest) = inventory();
    let app = app_router(test_state(pool, true))
        .fallback(|| async { (MISSING_ROUTE_STATUS, "API coverage missing-route sentinel") });
    let mut failures = Vec::new();

    for operation in operations.iter().filter(|operation| {
        operation.method == "GET"
            && !operation.has_path_parameters
            // Session-oriented auth routes are covered by dedicated auth suites.
            && !operation.path.starts_with("/api/v1/auth/")
            && operation
                .documented_statuses
                .iter()
                .any(|status| (200..300).contains(status))
    }) {
        let key = operation.key();
        let bearer = if manifest.public_operations.contains_key(&key) {
            None
        } else {
            Some(token.as_str())
        };
        let response = app
            .clone()
            .oneshot(request_for(operation, false, bearer))
            .await
            .unwrap_or_else(|error| panic!("{key}: router request failed: {error}"));
        let status = response.status();
        if !(200..300).contains(&status.as_u16()) {
            failures.push(format!(
                "{key}: collection GET returned {status}, expected 2xx"
            ));
            continue;
        }
        credit_status(
            &key,
            status.as_u16(),
            "api_coverage::authenticated_collection_gets",
        );
    }
    assert!(
        failures.is_empty(),
        "collection GET success coverage failures:\n{}",
        failures.join("\n")
    );
}

#[tokio::test]
async fn authenticated_project_scoped_gets_return_success() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping project-scoped GET success sweep: DATABASE_URL not set");
        return;
    };
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect API coverage database");
    vulyk_api::db::migrate(&pool)
        .await
        .expect("migrate API coverage database");
    let token = insert_admin_token(&pool).await;
    let (operations, _manifest) = inventory();
    let app = app_router(test_state(pool, true))
        .fallback(|| async { (MISSING_ROUTE_STATUS, "API coverage missing-route sentinel") });

    let suffix = uuid::Uuid::new_v4().simple();
    let create = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/projects",
            &token,
            Some(serde_json::json!({
                "name": format!("Coverage Project {suffix}"),
                "key": format!("CV{}", suffix.to_string()[..6].to_uppercase())
            })),
        ))
        .await
        .expect("create project");
    assert_eq!(
        create.status(),
        StatusCode::OK,
        "project create must succeed for scoped GET sweep"
    );
    let project = read_json(create).await;
    let project_id = project["id"].as_str().expect("project id");

    let mut failures = Vec::new();
    for operation in operations.iter().filter(|operation| {
        operation.method == "GET"
            && path_param_names(&operation.path) == ["project_id"]
            // Singular automation-repo requires a bound repo (dedicated suite).
            && !operation.path.ends_with("/automation-repo")
            // Export 200 needs query params; baseline also tracks a 400 cell.
            && !operation.path.ends_with("/reports/export")
            && operation
                .documented_statuses
                .iter()
                .any(|status| (200..300).contains(status))
    }) {
        let key = operation.key();
        let uri = replace_path_param(&operation.path, "project_id", project_id);
        let response = app
            .clone()
            .oneshot(json_request(Method::GET, &uri, &token, None))
            .await
            .unwrap_or_else(|error| panic!("{key}: router request failed: {error}"));
        let status = response.status();
        if !(200..300).contains(&status.as_u16()) {
            failures.push(format!(
                "{key}: project-scoped GET returned {status}, expected 2xx"
            ));
            continue;
        }
        credit_status(
            &key,
            status.as_u16(),
            "api_coverage::authenticated_project_scoped_gets",
        );
    }
    assert!(
        failures.is_empty(),
        "project-scoped GET success coverage failures:\n{}",
        failures.join("\n")
    );

    // Random project id → documented 404 for update/delete.
    let missing = "00000000-0000-4000-8000-000000000099";
    for (method, op_key) in [
        (Method::PUT, "PUT /api/v1/projects/{id}"),
        (Method::DELETE, "DELETE /api/v1/projects/{id}"),
    ] {
        let response = app
            .clone()
            .oneshot(json_request(
                method.clone(),
                format!("/api/v1/projects/{missing}"),
                &token,
                if method == Method::PUT {
                    Some(serde_json::json!({ "name": "Missing" }))
                } else {
                    None
                },
            ))
            .await
            .unwrap_or_else(|error| panic!("{op_key}: router request failed: {error}"));
        assert_eq!(
            response.status(),
            StatusCode::NOT_FOUND,
            "{op_key} missing project must return 404"
        );
        credit_status(
            op_key,
            404,
            "api_coverage::authenticated_project_scoped_gets",
        );
    }
}

#[tokio::test]
async fn authenticated_resource_crud_credits_easy_wins() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping resource CRUD credit sweep: DATABASE_URL not set");
        return;
    };
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect API coverage database");
    vulyk_api::db::migrate(&pool)
        .await
        .expect("migrate API coverage database");
    let token = insert_admin_token(&pool).await;
    let app = app_router(test_state(pool, true));
    let credit = |op: &str, status: u16| {
        credit_status(op, status, "api_coverage::authenticated_resource_crud");
    };

    let suffix = uuid::Uuid::new_v4().simple();
    let project_resp = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/projects",
            &token,
            Some(serde_json::json!({
                "name": format!("CRUD Coverage {suffix}"),
                "key": format!("CR{}", suffix.to_string()[..6].to_uppercase())
            })),
        ))
        .await
        .expect("create project");
    assert_eq!(project_resp.status(), StatusCode::OK);
    let project = read_json(project_resp).await;
    let project_id = project["id"].as_str().expect("project id").to_string();
    let p = |suffix: &str| format!("/api/v1/projects/{project_id}{suffix}");

    // Suite: GET + PUT (POST/DELETE credited by case_keys_folders / smoke).
    let suite = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/suites"),
                &token,
                Some(serde_json::json!({ "name": "Coverage suite" })),
            ))
            .await
            .expect("create suite"),
    )
    .await;
    let suite_id = suite["id"].as_str().expect("suite id").to_string();
    let suite_get = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/suites/{suite_id}")),
            &token,
            None,
        ))
        .await
        .expect("get suite");
    assert_eq!(suite_get.status(), StatusCode::OK);
    credit("GET /api/v1/projects/{project_id}/suites/{suite_id}", 200);
    let suite_put = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/suites/{suite_id}")),
            &token,
            Some(serde_json::json!({ "name": "Coverage suite renamed" })),
        ))
        .await
        .expect("put suite");
    assert_eq!(suite_put.status(), StatusCode::OK);
    credit("PUT /api/v1/projects/{project_id}/suites/{suite_id}", 200);

    // Tag CRUD success cells.
    let tag = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/tags"),
                &token,
                Some(serde_json::json!({ "name": "coverage-tag", "color": "#123456" })),
            ))
            .await
            .expect("create tag"),
    )
    .await;
    assert!(tag.get("id").is_some());
    credit("POST /api/v1/projects/{project_id}/tags", 200);
    let tag_id = tag["id"].as_str().expect("tag id").to_string();
    let tag_get = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/tags/{tag_id}")),
            &token,
            None,
        ))
        .await
        .expect("get tag");
    assert_eq!(tag_get.status(), StatusCode::OK);
    credit("GET /api/v1/projects/{project_id}/tags/{tag_id}", 200);
    let tag_put = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/tags/{tag_id}")),
            &token,
            Some(serde_json::json!({ "name": "coverage-tag-2" })),
        ))
        .await
        .expect("put tag");
    assert_eq!(tag_put.status(), StatusCode::OK);
    credit("PUT /api/v1/projects/{project_id}/tags/{tag_id}", 200);
    let tag_del = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            p(&format!("/tags/{tag_id}")),
            &token,
            None,
        ))
        .await
        .expect("delete tag");
    assert_eq!(tag_del.status(), StatusCode::NO_CONTENT);
    credit("DELETE /api/v1/projects/{project_id}/tags/{tag_id}", 204);

    // Plan / campaign update + delete.
    let plan = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/plans"),
                &token,
                Some(serde_json::json!({ "name": "Coverage plan" })),
            ))
            .await
            .expect("create plan"),
    )
    .await;
    let plan_id = plan["plan"]["id"].as_str().expect("plan id").to_string();
    let plan_put = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/plans/{plan_id}")),
            &token,
            Some(serde_json::json!({ "name": "Coverage plan renamed" })),
        ))
        .await
        .expect("put plan");
    assert_eq!(plan_put.status(), StatusCode::OK);
    credit("PUT /api/v1/projects/{project_id}/plans/{plan_id}", 200);
    let plan_del = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            p(&format!("/plans/{plan_id}")),
            &token,
            None,
        ))
        .await
        .expect("delete plan");
    assert_eq!(plan_del.status(), StatusCode::NO_CONTENT);
    credit("DELETE /api/v1/projects/{project_id}/plans/{plan_id}", 204);

    let campaign = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/campaigns"),
                &token,
                Some(serde_json::json!({ "name": "Coverage campaign" })),
            ))
            .await
            .expect("create campaign"),
    )
    .await;
    let campaign_id = campaign["id"].as_str().expect("campaign id").to_string();
    let campaign_put = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/campaigns/{campaign_id}")),
            &token,
            Some(serde_json::json!({ "name": "Coverage campaign renamed" })),
        ))
        .await
        .expect("put campaign");
    assert_eq!(campaign_put.status(), StatusCode::OK);
    credit(
        "PUT /api/v1/projects/{project_id}/campaigns/{campaign_id}",
        200,
    );

    let iteration = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p(&format!("/campaigns/{campaign_id}/iterations")),
                &token,
                Some(serde_json::json!({ "name": "Coverage iteration" })),
            ))
            .await
            .expect("create iteration"),
    )
    .await;
    credit(
        "POST /api/v1/projects/{project_id}/campaigns/{campaign_id}/iterations",
        200,
    );
    let iteration_top = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            p("/iterations"),
            &token,
            Some(serde_json::json!({
                "name": "Coverage iteration top",
                "campaign_id": campaign_id
            })),
        ))
        .await
        .expect("create iteration top");
    assert_eq!(iteration_top.status(), StatusCode::OK);
    credit("POST /api/v1/projects/{project_id}/iterations", 200);
    let iteration_id = iteration["id"].as_str().expect("iteration id").to_string();
    let iter_get = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/iterations/{iteration_id}")),
            &token,
            None,
        ))
        .await
        .expect("get iteration");
    assert_eq!(iter_get.status(), StatusCode::OK);
    credit(
        "GET /api/v1/projects/{project_id}/iterations/{iteration_id}",
        200,
    );
    for suffix_path in [
        format!("/iterations/{iteration_id}/dashboard"),
        format!("/iterations/{iteration_id}/items"),
        format!("/iterations/{iteration_id}/suites"),
        format!("/campaigns/{campaign_id}/iterations"),
    ] {
        let response = app
            .clone()
            .oneshot(json_request(Method::GET, p(&suffix_path), &token, None))
            .await
            .expect("iteration collection GET");
        assert_eq!(
            response.status(),
            StatusCode::OK,
            "GET {suffix_path} must succeed"
        );
    }
    credit(
        "GET /api/v1/projects/{project_id}/iterations/{iteration_id}/dashboard",
        200,
    );
    credit(
        "GET /api/v1/projects/{project_id}/iterations/{iteration_id}/items",
        200,
    );
    credit(
        "GET /api/v1/projects/{project_id}/iterations/{iteration_id}/suites",
        200,
    );
    credit(
        "GET /api/v1/projects/{project_id}/campaigns/{campaign_id}/iterations",
        200,
    );
    let iter_put = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/iterations/{iteration_id}")),
            &token,
            Some(serde_json::json!({ "name": "Coverage iteration renamed" })),
        ))
        .await
        .expect("put iteration");
    assert_eq!(iter_put.status(), StatusCode::OK);
    credit(
        "PUT /api/v1/projects/{project_id}/iterations/{iteration_id}",
        200,
    );
    let iter_del = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            p(&format!("/iterations/{iteration_id}")),
            &token,
            None,
        ))
        .await
        .expect("delete iteration");
    assert_eq!(iter_del.status(), StatusCode::NO_CONTENT);
    credit(
        "DELETE /api/v1/projects/{project_id}/iterations/{iteration_id}",
        204,
    );

    let campaign_del = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            p(&format!("/campaigns/{campaign_id}")),
            &token,
            None,
        ))
        .await
        .expect("delete campaign");
    assert_eq!(campaign_del.status(), StatusCode::NO_CONTENT);
    credit(
        "DELETE /api/v1/projects/{project_id}/campaigns/{campaign_id}",
        204,
    );

    // Requirements + folder GET-by-id / create / update / delete.
    let folder = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/requirement-folders"),
                &token,
                Some(serde_json::json!({ "name": "Coverage req folder" })),
            ))
            .await
            .expect("create requirement folder"),
    )
    .await;
    credit(
        "POST /api/v1/projects/{project_id}/requirement-folders",
        200,
    );
    let folder_id = folder["id"].as_str().expect("folder id").to_string();
    let folder_get = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/requirement-folders/{folder_id}")),
            &token,
            None,
        ))
        .await
        .expect("get requirement folder");
    assert_eq!(folder_get.status(), StatusCode::OK);
    credit(
        "GET /api/v1/projects/{project_id}/requirement-folders/{folder_id}",
        200,
    );

    let requirement = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/requirements"),
                &token,
                Some(serde_json::json!({
                    "title": "Coverage requirement",
                    "folder_id": folder_id
                })),
            ))
            .await
            .expect("create requirement"),
    )
    .await;
    credit("POST /api/v1/projects/{project_id}/requirements", 200);
    let requirement_id = requirement["id"]
        .as_str()
        .expect("requirement id")
        .to_string();
    let req_put = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/requirements/{requirement_id}")),
            &token,
            Some(serde_json::json!({ "title": "Coverage requirement renamed" })),
        ))
        .await
        .expect("put requirement");
    assert_eq!(req_put.status(), StatusCode::OK);
    credit("PUT /api/v1/projects/{project_id}/requirements/{id}", 200);
    let req_del = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            p(&format!("/requirements/{requirement_id}")),
            &token,
            None,
        ))
        .await
        .expect("delete requirement");
    assert_eq!(req_del.status(), StatusCode::NO_CONTENT);
    credit(
        "DELETE /api/v1/projects/{project_id}/requirements/{id}",
        204,
    );
}

#[tokio::test]
async fn authenticated_resource_crud_credits_round_two() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping resource CRUD credit sweep round two: DATABASE_URL not set");
        return;
    };
    std::env::set_var("VULYK_EGRESS_ALLOW_PRIVATE", "1");
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect API coverage database");
    vulyk_api::db::migrate(&pool)
        .await
        .expect("migrate API coverage database");
    let token = insert_admin_token(&pool).await;
    let app = app_router(test_state(pool.clone(), true));
    let credit = |op: &str, status: u16| {
        credit_status(op, status, "api_coverage::authenticated_resource_crud_r2");
    };

    let suffix = uuid::Uuid::new_v4().simple();
    let project_key = format!("R2{}", suffix.to_string()[..6].to_uppercase());
    let project_resp = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/projects",
            &token,
            Some(serde_json::json!({
                "name": format!("CRUD R2 {suffix}"),
                "key": project_key
            })),
        ))
        .await
        .expect("create project");
    assert_eq!(project_resp.status(), StatusCode::OK);
    let project = read_json(project_resp).await;
    let project_id = project["id"].as_str().expect("project id").to_string();
    let p = |suffix: &str| format!("/api/v1/projects/{project_id}{suffix}");

    // Duplicate project key → 409.
    let dup_project = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/projects",
            &token,
            Some(serde_json::json!({
                "name": format!("CRUD R2 dup {suffix}"),
                "key": project_key
            })),
        ))
        .await
        .expect("dup project");
    assert_eq!(dup_project.status(), StatusCode::CONFLICT);
    credit("POST /api/v1/projects", 409);

    // Configuration group + configuration GET/PUT/DELETE + 409s.
    let group = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/configuration-groups"),
                &token,
                Some(serde_json::json!({ "name": "Browser" })),
            ))
            .await
            .expect("create configuration group"),
    )
    .await;
    let group_id = group["id"].as_str().expect("group id").to_string();
    let _group2 = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/configuration-groups"),
                &token,
                Some(serde_json::json!({ "name": "OS" })),
            ))
            .await
            .expect("create second configuration group"),
    )
    .await;
    let group_get = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/configuration-groups/{group_id}")),
            &token,
            None,
        ))
        .await
        .expect("get configuration group");
    assert_eq!(group_get.status(), StatusCode::OK);
    credit(
        "GET /api/v1/projects/{project_id}/configuration-groups/{group_id}",
        200,
    );
    let group_put = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/configuration-groups/{group_id}")),
            &token,
            Some(serde_json::json!({ "name": "Browser renamed" })),
        ))
        .await
        .expect("put configuration group");
    assert_eq!(group_put.status(), StatusCode::OK);
    credit(
        "PUT /api/v1/projects/{project_id}/configuration-groups/{group_id}",
        200,
    );
    let group_conflict = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/configuration-groups/{group_id}")),
            &token,
            Some(serde_json::json!({ "name": "OS" })),
        ))
        .await
        .expect("put configuration group conflict");
    assert_eq!(group_conflict.status(), StatusCode::CONFLICT);
    credit(
        "PUT /api/v1/projects/{project_id}/configuration-groups/{group_id}",
        409,
    );

    let cfg = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p(&format!("/configuration-groups/{group_id}/configurations")),
                &token,
                Some(serde_json::json!({
                    "name": "Chrome",
                    "variables": { "browser": "Chrome" }
                })),
            ))
            .await
            .expect("create configuration"),
    )
    .await;
    let cfg_id = cfg["id"].as_str().expect("configuration id").to_string();
    let cfg_dup = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            p(&format!("/configuration-groups/{group_id}/configurations")),
            &token,
            Some(serde_json::json!({ "name": "Chrome" })),
        ))
        .await
        .expect("dup configuration");
    assert_eq!(cfg_dup.status(), StatusCode::CONFLICT);
    credit(
        "POST /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations",
        409,
    );
    let cfg_alt = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p(&format!("/configuration-groups/{group_id}/configurations")),
                &token,
                Some(serde_json::json!({
                    "name": "Firefox",
                    "variables": { "browser": "Firefox" }
                })),
            ))
            .await
            .expect("create second configuration"),
    )
    .await;
    let cfg_list = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/configuration-groups/{group_id}/configurations")),
            &token,
            None,
        ))
        .await
        .expect("list configurations");
    assert_eq!(cfg_list.status(), StatusCode::OK);
    credit(
        "GET /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations",
        200,
    );
    let cfg_get = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!(
                "/configuration-groups/{group_id}/configurations/{cfg_id}"
            )),
            &token,
            None,
        ))
        .await
        .expect("get configuration");
    assert_eq!(cfg_get.status(), StatusCode::OK);
    credit(
        "GET /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id}",
        200,
    );
    let cfg_put_conflict = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!(
                "/configuration-groups/{group_id}/configurations/{cfg_id}"
            )),
            &token,
            Some(serde_json::json!({ "name": "Firefox" })),
        ))
        .await
        .expect("put configuration conflict");
    assert_eq!(cfg_put_conflict.status(), StatusCode::CONFLICT);
    credit(
        "PUT /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id}",
        409,
    );
    let _ = cfg_alt;
    let cfg_del = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            p(&format!(
                "/configuration-groups/{group_id}/configurations/{cfg_id}"
            )),
            &token,
            None,
        ))
        .await
        .expect("delete configuration");
    assert_eq!(cfg_del.status(), StatusCode::NO_CONTENT);
    credit(
        "DELETE /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id}",
        204,
    );

    // Admin option-list items POST/PUT/reorder.
    let list = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/admin/lists",
                &token,
                Some(serde_json::json!({
                    "key": format!("r2_{suffix}"),
                    "name": "R2 browsers",
                    "items": [
                        { "label": "Chrome", "key": "chrome", "sort_order": 0 },
                        { "label": "Firefox", "key": "firefox", "sort_order": 1 }
                    ]
                })),
            ))
            .await
            .expect("create admin list"),
    )
    .await;
    let list_id = list["id"].as_str().expect("list id").to_string();
    let item_a = list["items"][0]["id"].as_str().expect("item a").to_string();
    let item_b = list["items"][1]["id"].as_str().expect("item b").to_string();
    let item_new = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/admin/lists/{list_id}/items"),
                &token,
                Some(serde_json::json!({
                    "label": "Safari",
                    "key": "safari",
                    "sort_order": 2
                })),
            ))
            .await
            .expect("create list item"),
    )
    .await;
    credit("POST /api/v1/admin/lists/{id}/items", 200);
    let item_c = item_new["id"].as_str().expect("item c").to_string();
    let item_put = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/admin/lists/{list_id}/items/{item_c}"),
            &token,
            Some(serde_json::json!({ "label": "Safari renamed" })),
        ))
        .await
        .expect("put list item");
    assert_eq!(item_put.status(), StatusCode::OK);
    credit("PUT /api/v1/admin/lists/{id}/items/{item_id}", 200);
    let reorder = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/admin/lists/{list_id}/items/reorder"),
            &token,
            Some(serde_json::json!({
                "item_ids": [item_c, item_b, item_a]
            })),
        ))
        .await
        .expect("reorder list items");
    assert_eq!(reorder.status(), StatusCode::OK);
    credit("PUT /api/v1/admin/lists/{id}/items/reorder", 200);

    // Documents GET-by-id.
    let doc = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/documents"),
                &token,
                Some(serde_json::json!({
                    "name": "notes.txt",
                    "content": "Coverage document body"
                })),
            ))
            .await
            .expect("create document"),
    )
    .await;
    let document_id = doc["id"].as_str().expect("document id").to_string();
    let doc_get = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/documents/{document_id}")),
            &token,
            None,
        ))
        .await
        .expect("get document");
    assert_eq!(doc_get.status(), StatusCode::OK);
    credit(
        "GET /api/v1/projects/{project_id}/documents/{document_id}",
        200,
    );

    // Case + dataset binding GET, version snapshot GET, requirements link/unlink.
    let case = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/cases"),
                &token,
                Some(serde_json::json!({
                    "title": "Coverage case R2",
                    "steps": [{ "action": "Open app", "expected_result": "Loads" }]
                })),
            ))
            .await
            .expect("create case"),
    )
    .await;
    let case_id = case["case"]["id"].as_str().expect("case id").to_string();
    let dataset = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/datasets"),
                &token,
                Some(serde_json::json!({
                    "name": "Browsers",
                    "parameters": [{ "name": "browser" }],
                    "rows": [{ "label": "Chrome", "values": { "browser": "Chrome" } }]
                })),
            ))
            .await
            .expect("create dataset"),
    )
    .await;
    let dataset_id = dataset["id"].as_str().expect("dataset id").to_string();
    let _bound = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/cases/{case_id}/dataset")),
            &token,
            Some(serde_json::json!({ "dataset_id": dataset_id })),
        ))
        .await
        .expect("bind dataset");
    let dataset_get = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/cases/{case_id}/dataset")),
            &token,
            None,
        ))
        .await
        .expect("get case dataset");
    assert_eq!(dataset_get.status(), StatusCode::OK);
    credit(
        "GET /api/v1/projects/{project_id}/cases/{case_id}/dataset",
        200,
    );
    let ds2 = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/datasets"),
                &token,
                Some(serde_json::json!({
                    "name": "Browsers 2",
                    "parameters": [{ "name": "browser" }]
                })),
            ))
            .await
            .expect("create dataset 2"),
    )
    .await;
    let ds2_id = ds2["id"].as_str().expect("dataset 2 id").to_string();
    let ds_conflict = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/datasets/{ds2_id}")),
            &token,
            Some(serde_json::json!({ "name": "Browsers" })),
        ))
        .await
        .expect("dataset rename conflict");
    assert_eq!(ds_conflict.status(), StatusCode::CONFLICT);
    credit(
        "PUT /api/v1/projects/{project_id}/datasets/{dataset_id}",
        409,
    );

    let version_get = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/cases/{case_id}/versions/1")),
            &token,
            None,
        ))
        .await
        .expect("get case version");
    assert_eq!(version_get.status(), StatusCode::OK);
    credit(
        "GET /api/v1/projects/{project_id}/cases/{case_id}/versions/{version}",
        200,
    );
    let case_conflict = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/cases/{case_id}")),
            &token,
            Some(serde_json::json!({
                "title": "stale",
                "expected_version": 999
            })),
        ))
        .await
        .expect("case version conflict");
    assert_eq!(case_conflict.status(), StatusCode::CONFLICT);
    credit("PUT /api/v1/projects/{project_id}/cases/{case_id}", 409);

    let requirement = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/requirements"),
                &token,
                Some(serde_json::json!({ "title": "Coverage requirement R2" })),
            ))
            .await
            .expect("create requirement"),
    )
    .await;
    let requirement_id = requirement["id"]
        .as_str()
        .expect("requirement id")
        .to_string();
    let link = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            p("/requirements:link"),
            &token,
            Some(serde_json::json!({
                "case_id": case_id,
                "requirement_id": requirement_id
            })),
        ))
        .await
        .expect("link requirement");
    assert_eq!(link.status(), StatusCode::OK);
    let case_reqs = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/cases/{case_id}/requirements")),
            &token,
            None,
        ))
        .await
        .expect("list case requirements");
    assert_eq!(case_reqs.status(), StatusCode::OK);
    credit(
        "GET /api/v1/projects/{project_id}/cases/{case_id}/requirements",
        200,
    );
    let unlink = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            p("/requirements:unlink"),
            &token,
            Some(serde_json::json!({
                "case_id": case_id,
                "requirement_id": requirement_id
            })),
        ))
        .await
        .expect("unlink requirement");
    assert_eq!(unlink.status(), StatusCode::NO_CONTENT);
    credit(
        "POST /api/v1/projects/{project_id}/requirements:unlink",
        204,
    );

    // Attachments GET/DELETE (POST already credited by smoke).
    let attachment = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/attachments"),
                &token,
                Some(serde_json::json!({
                    "entity_type": "case",
                    "entity_id": case_id,
                    "filename": "note.txt",
                    "content_type": "text/plain",
                    "content_base64": "b2s="
                })),
            ))
            .await
            .expect("create attachment"),
    )
    .await;
    let attachment_id = attachment["id"]
        .as_str()
        .expect("attachment id")
        .to_string();
    let att_get = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/attachments/{attachment_id}")),
            &token,
            None,
        ))
        .await
        .expect("get attachment");
    assert_eq!(att_get.status(), StatusCode::OK);
    credit(
        "GET /api/v1/projects/{project_id}/attachments/{attachment_id}",
        200,
    );
    let att_del = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            p(&format!("/attachments/{attachment_id}")),
            &token,
            None,
        ))
        .await
        .expect("delete attachment");
    assert_eq!(att_del.status(), StatusCode::NO_CONTENT);
    credit(
        "DELETE /api/v1/projects/{project_id}/attachments/{attachment_id}",
        204,
    );

    // Shared-steps + LLM context-preset name conflicts on PUT.
    let shared = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/shared-steps"),
                &token,
                Some(serde_json::json!({
                    "name": "Login",
                    "lines": [{ "action": "Open login" }]
                })),
            ))
            .await
            .expect("create shared step"),
    )
    .await;
    let shared_id = shared["id"].as_str().expect("shared id").to_string();
    let _shared2 = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/shared-steps"),
                &token,
                Some(serde_json::json!({
                    "name": "Logout",
                    "lines": [{ "action": "Click logout" }]
                })),
            ))
            .await
            .expect("create shared step 2"),
    )
    .await;
    let shared_conflict = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/shared-steps/{shared_id}")),
            &token,
            Some(serde_json::json!({ "name": "Logout" })),
        ))
        .await
        .expect("shared step rename conflict");
    assert_eq!(shared_conflict.status(), StatusCode::CONFLICT);
    credit(
        "PUT /api/v1/projects/{project_id}/shared-steps/{shared_step_id}",
        409,
    );

    let preset = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/llm/context-presets"),
                &token,
                Some(serde_json::json!({
                    "name": "Default",
                    "payload": { "requirements_text": "Coverage", "token_budget": 1000 }
                })),
            ))
            .await
            .expect("create context preset"),
    )
    .await;
    let preset_id = preset["id"].as_str().expect("preset id").to_string();
    let _preset2 = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/llm/context-presets"),
                &token,
                Some(serde_json::json!({
                    "name": "Alt",
                    "payload": { "requirements_text": "Alt", "token_budget": 1000 }
                })),
            ))
            .await
            .expect("create context preset 2"),
    )
    .await;
    let preset_conflict = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/llm/context-presets/{preset_id}")),
            &token,
            Some(serde_json::json!({ "name": "Alt" })),
        ))
        .await
        .expect("preset rename conflict");
    assert_eq!(preset_conflict.status(), StatusCode::CONFLICT);
    credit(
        "PUT /api/v1/projects/{project_id}/llm/context-presets/{preset_id}",
        409,
    );

    // Membership PUT/DELETE via second user.
    let member_user = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/users",
                &token,
                Some(serde_json::json!({
                    "email": format!("r2-member-{suffix}@example.com"),
                    "display_name": "R2 Member",
                    "password": format!("Member-{suffix}-Aa1!")
                })),
            ))
            .await
            .expect("create member user"),
    )
    .await;
    let member_user_id = member_user["id"]
        .as_str()
        .expect("member user id")
        .to_string();
    let membership = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/memberships"),
                &token,
                Some(serde_json::json!({
                    "user_id": member_user_id,
                    "role": "developer"
                })),
            ))
            .await
            .expect("create membership"),
    )
    .await;
    let membership_id = membership["id"]
        .as_str()
        .expect("membership id")
        .to_string();
    let membership_put = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/memberships/{membership_id}")),
            &token,
            Some(serde_json::json!({ "role": "viewer" })),
        ))
        .await
        .expect("put membership");
    assert_eq!(membership_put.status(), StatusCode::OK);
    credit(
        "PUT /api/v1/projects/{project_id}/memberships/{membership_id}",
        200,
    );
    let membership_del = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            p(&format!("/memberships/{membership_id}")),
            &token,
            None,
        ))
        .await
        .expect("delete membership");
    assert_eq!(membership_del.status(), StatusCode::NO_CONTENT);
    credit(
        "DELETE /api/v1/projects/{project_id}/memberships/{membership_id}",
        204,
    );

    // CI token revoke.
    let ci_token = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/ci-tokens"),
                &token,
                Some(serde_json::json!({ "name": "coverage-ci" })),
            ))
            .await
            .expect("create ci token"),
    )
    .await;
    let ci_token_id = ci_token["token"]["id"]
        .as_str()
        .or_else(|| ci_token["id"].as_str())
        .expect("ci token id")
        .to_string();
    let ci_token_del = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            p(&format!("/ci-tokens/{ci_token_id}")),
            &token,
            None,
        ))
        .await
        .expect("delete ci token");
    assert_eq!(ci_token_del.status(), StatusCode::NO_CONTENT);
    credit(
        "DELETE /api/v1/projects/{project_id}/ci-tokens/{token_id}",
        204,
    );

    // Outbound webhook CRUD (public HTTPS URL; egress hatch enabled above).
    let webhook = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/outbound-webhooks"),
                &token,
                Some(serde_json::json!({
                    "name": "coverage-hook",
                    "url": "https://example.com/vulyk-hook",
                    "events": ["case.created"],
                    "format": "generic",
                    "enabled": true
                })),
            ))
            .await
            .expect("create outbound webhook"),
    )
    .await;
    credit("POST /api/v1/projects/{project_id}/outbound-webhooks", 200);
    let webhook_id = webhook["endpoint"]["id"]
        .as_str()
        .or_else(|| webhook["id"].as_str())
        .expect("webhook id")
        .to_string();
    let webhook_get = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/outbound-webhooks/{webhook_id}")),
            &token,
            None,
        ))
        .await
        .expect("get outbound webhook");
    assert_eq!(webhook_get.status(), StatusCode::OK);
    credit(
        "GET /api/v1/projects/{project_id}/outbound-webhooks/{id}",
        200,
    );
    let deliveries = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/outbound-webhooks/{webhook_id}/deliveries")),
            &token,
            None,
        ))
        .await
        .expect("list deliveries");
    assert_eq!(deliveries.status(), StatusCode::OK);
    credit(
        "GET /api/v1/projects/{project_id}/outbound-webhooks/{id}/deliveries",
        200,
    );
    let webhook_put = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/outbound-webhooks/{webhook_id}")),
            &token,
            Some(serde_json::json!({ "name": "coverage-hook-renamed" })),
        ))
        .await
        .expect("put outbound webhook");
    assert_eq!(webhook_put.status(), StatusCode::OK);
    credit(
        "PUT /api/v1/projects/{project_id}/outbound-webhooks/{id}",
        200,
    );
    let webhook_del = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            p(&format!("/outbound-webhooks/{webhook_id}")),
            &token,
            None,
        ))
        .await
        .expect("delete outbound webhook");
    assert_eq!(webhook_del.status(), StatusCode::NO_CONTENT);
    credit(
        "DELETE /api/v1/projects/{project_id}/outbound-webhooks/{id}",
        204,
    );

    // Project custom-field GET/PUT/override/DELETE (+ add of a selected-scope field).
    let field = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/custom-fields"),
                &token,
                Some(serde_json::json!({
                    "name": "Severity",
                    "field_type": "text",
                    "key": format!("sev_{suffix}")
                })),
            ))
            .await
            .expect("create custom field"),
    )
    .await;
    let field_id = field["id"].as_str().expect("field id").to_string();
    let field_get = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/custom-fields/{field_id}")),
            &token,
            None,
        ))
        .await
        .expect("get custom field");
    assert_eq!(field_get.status(), StatusCode::OK);
    credit(
        "GET /api/v1/projects/{project_id}/custom-fields/{field_id}",
        200,
    );
    let field_put = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/custom-fields/{field_id}")),
            &token,
            Some(serde_json::json!({ "name": "Severity renamed" })),
        ))
        .await
        .expect("put custom field");
    assert_eq!(field_put.status(), StatusCode::OK);
    credit(
        "PUT /api/v1/projects/{project_id}/custom-fields/{field_id}",
        200,
    );
    let field_override = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/custom-fields/{field_id}/override")),
            &token,
            Some(serde_json::json!({
                "required_override": true,
                "enabled": true
            })),
        ))
        .await
        .expect("override custom field");
    assert_eq!(field_override.status(), StatusCode::OK);
    credit(
        "PUT /api/v1/projects/{project_id}/custom-fields/{field_id}/override",
        200,
    );
    // Selected-scope field seeded on a throwaway project so it is "available to add".
    let other_project = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/projects",
                &token,
                Some(serde_json::json!({
                    "name": format!("CRUD R2 other {suffix}"),
                    "key": format!("O2{}", suffix.to_string()[..6].to_uppercase())
                })),
            ))
            .await
            .expect("create other project"),
    )
    .await;
    let other_project_id = other_project["id"].as_str().expect("other project id");
    let admin_field_resp = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/custom-fields",
            &token,
            Some(serde_json::json!({
                "key": format!("avail_{suffix}"),
                "name": "Available field",
                "field_type": "text",
                "entity": "test_case",
                "scope": "selected",
                "project_ids": [other_project_id]
            })),
        ))
        .await
        .expect("create admin available field");
    assert_eq!(
        admin_field_resp.status(),
        StatusCode::OK,
        "admin custom field create must succeed"
    );
    let admin_field = read_json(admin_field_resp).await;
    let admin_field_id = admin_field["id"]
        .as_str()
        .expect("admin field id")
        .to_string();
    // Disable on the throwaway project so it appears in available-to-add for the main one.
    let _ = sqlx::query(
        "UPDATE custom_field_projects SET enabled = FALSE WHERE field_id = $1 AND project_id = $2",
    )
    .bind(uuid::Uuid::parse_str(&admin_field_id).unwrap())
    .bind(uuid::Uuid::parse_str(other_project_id).unwrap())
    .execute(&pool)
    .await
    .expect("disable throwaway project field link");
    let field_add = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            p(&format!("/custom-fields/{admin_field_id}/add")),
            &token,
            Some(serde_json::json!({})),
        ))
        .await
        .expect("add custom field to project");
    assert_eq!(field_add.status(), StatusCode::OK);
    credit(
        "POST /api/v1/projects/{project_id}/custom-fields/{field_id}/add",
        200,
    );
    let field_del = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            p(&format!("/custom-fields/{field_id}")),
            &token,
            None,
        ))
        .await
        .expect("delete custom field");
    assert!(
        field_del.status().is_success(),
        "delete custom field returned {}",
        field_del.status()
    );
    credit(
        "DELETE /api/v1/projects/{project_id}/custom-fields/{field_id}",
        200,
    );

    // Run items GET + run PUT/DELETE.
    let run = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/runs"),
                &token,
                Some(serde_json::json!({
                    "name": "Coverage run R2",
                    "case_ids": [case_id],
                    "start": true
                })),
            ))
            .await
            .expect("create run"),
    )
    .await;
    let run_id = run["run"]["id"]
        .as_str()
        .or_else(|| run["id"].as_str())
        .expect("run id")
        .to_string();
    let items = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/runs/{run_id}/items")),
            &token,
            None,
        ))
        .await
        .expect("list run items");
    assert_eq!(items.status(), StatusCode::OK);
    credit("GET /api/v1/projects/{project_id}/runs/{run_id}/items", 200);
    let history = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/runs/{run_id}/results/history")),
            &token,
            None,
        ))
        .await
        .expect("run results history");
    assert_eq!(history.status(), StatusCode::OK);
    credit(
        "GET /api/v1/projects/{project_id}/runs/{run_id}/results/history",
        200,
    );
    let items_json = read_json(
        app.clone()
            .oneshot(json_request(
                Method::GET,
                p(&format!("/runs/{run_id}/items")),
                &token,
                None,
            ))
            .await
            .expect("list run items again"),
    )
    .await;
    let item_id = items_json["items"][0]["item"]["id"]
        .as_str()
        .or_else(|| items_json["items"][0]["id"].as_str())
        .or_else(|| items_json[0]["item"]["id"].as_str())
        .or_else(|| items_json[0]["id"].as_str())
        .expect("run item id")
        .to_string();
    let item_results = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/runs/{run_id}/items/{item_id}/results")),
            &token,
            None,
        ))
        .await
        .expect("item results");
    assert_eq!(item_results.status(), StatusCode::OK);
    credit(
        "GET /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}/results",
        200,
    );
    let item_put = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/runs/{run_id}/items/{item_id}")),
            &token,
            Some(serde_json::json!({ "comment": "coverage note", "status": "Passed" })),
        ))
        .await
        .expect("put run item");
    assert_eq!(item_put.status(), StatusCode::OK);
    credit(
        "PUT /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}",
        200,
    );
    let run_put = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/runs/{run_id}")),
            &token,
            Some(serde_json::json!({ "name": "Coverage run R2 renamed" })),
        ))
        .await
        .expect("put run");
    assert_eq!(run_put.status(), StatusCode::OK);
    credit("PUT /api/v1/projects/{project_id}/runs/{run_id}", 200);
    let run_results = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            p(&format!("/runs/{run_id}/results")),
            &token,
            Some(serde_json::json!({
                "results": [{
                    "case_id": case_id,
                    "status": "passed"
                }]
            })),
        ))
        .await
        .expect("post run results");
    assert_eq!(run_results.status(), StatusCode::OK);
    credit(
        "POST /api/v1/projects/{project_id}/runs/{run_id}/results",
        200,
    );
    let run_del = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            p(&format!("/runs/{run_id}")),
            &token,
            None,
        ))
        .await
        .expect("delete run");
    assert_eq!(run_del.status(), StatusCode::NO_CONTENT);
    credit("DELETE /api/v1/projects/{project_id}/runs/{run_id}", 204);

    // Cheap auth/webhook error cells.
    let mfa_unauth = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/auth/mfa/verify",
            &token,
            Some(serde_json::json!({
                "mfa_token": "not-a-real-mfa-token",
                "code": "000000"
            })),
        ))
        .await
        .expect("mfa verify bad token");
    assert_eq!(mfa_unauth.status(), StatusCode::UNAUTHORIZED);
    credit("POST /api/v1/auth/mfa/verify", 401);

    let missing_invite = uuid::Uuid::new_v4();
    let invite_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/admin/invites/{missing_invite}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing invite");
    assert_eq!(invite_404.status(), StatusCode::NOT_FOUND);
    credit("DELETE /api/v1/admin/invites/{id}", 404);

    let export_400 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p("/reports/export?format=csv&report=run"),
            &token,
            None,
        ))
        .await
        .expect("export missing run_id");
    assert_eq!(export_400.status(), StatusCode::BAD_REQUEST);
    credit("GET /api/v1/projects/{project_id}/reports/export", 400);

    let export_ctrf_400 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p("/reports/export?format=ctrf&report=dashboard"),
            &token,
            None,
        ))
        .await
        .expect("ctrf without report=run");
    assert_eq!(export_ctrf_400.status(), StatusCode::BAD_REQUEST);

    let member_token = {
        // Non-admin JWT for 403 sample-data cells.
        let email = format!("r2-nonadmin-{suffix}@example.com");
        let password = format!("NonAdmin-{suffix}-Aa1!");
        let user_id: uuid::Uuid = sqlx::query_scalar(
            r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
               VALUES ($1, 'R2 NonAdmin', $2, FALSE) RETURNING id"#,
        )
        .bind(&email)
        .bind(vulyk_api::auth::hash_password(&password).expect("hash"))
        .fetch_one(&pool)
        .await
        .expect("insert non-admin");
        vulyk_api::auth::issue_jwt(user_id, &email, false, "api-coverage-test-jwt-secret", 1)
            .expect("issue non-admin JWT")
    };
    let export_403 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!(
                "/reports/export?format=ctrf&report=run&run_id={run_id}"
            )),
            &member_token,
            None,
        ))
        .await
        .expect("export as non-member");
    assert_eq!(export_403.status(), StatusCode::FORBIDDEN);
    credit("GET /api/v1/projects/{project_id}/reports/export", 403);

    let export_404 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!(
                "/reports/export?format=ctrf&report=run&run_id={}",
                uuid::Uuid::new_v4()
            )),
            &token,
            None,
        ))
        .await
        .expect("export missing run");
    assert_eq!(export_404.status(), StatusCode::NOT_FOUND);
    credit("GET /api/v1/projects/{project_id}/reports/export", 404);

    let sample_get_403 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            "/api/v1/admin/sample-data",
            &member_token,
            None,
        ))
        .await
        .expect("sample-data get as non-admin");
    assert_eq!(sample_get_403.status(), StatusCode::FORBIDDEN);
    credit("GET /api/v1/admin/sample-data", 403);
    let sample_reseed_403 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/sample-data/reseed",
            &member_token,
            Some(serde_json::json!({ "locale": "en" })),
        ))
        .await
        .expect("sample-data reseed as non-admin");
    assert_eq!(sample_reseed_403.status(), StatusCode::FORBIDDEN);
    credit("POST /api/v1/admin/sample-data/reseed", 403);
    let users_403 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/users",
            &member_token,
            Some(serde_json::json!({
                "email": format!("r2-denied-{suffix}@example.com"),
                "display_name": "Denied",
                "password": format!("Denied-{suffix}-Aa1!")
            })),
        ))
        .await
        .expect("create user as non-admin");
    assert_eq!(users_403.status(), StatusCode::FORBIDDEN);
    credit("POST /api/v1/users", 403);

    // Project 403 cells: non-member JWT cannot view/update/delete; scoped API tokens cannot create.
    let project_get_403 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/projects/{project_id}"),
            &member_token,
            None,
        ))
        .await
        .expect("get project as non-member");
    assert_eq!(project_get_403.status(), StatusCode::FORBIDDEN);
    credit("GET /api/v1/projects/{id}", 403);
    let project_put_403 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}"),
            &member_token,
            Some(serde_json::json!({ "name": "Nope" })),
        ))
        .await
        .expect("put project as non-member");
    assert_eq!(project_put_403.status(), StatusCode::FORBIDDEN);
    credit("PUT /api/v1/projects/{id}", 403);
    let project_del_403 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}"),
            &member_token,
            None,
        ))
        .await
        .expect("delete project as non-member");
    assert_eq!(project_del_403.status(), StatusCode::FORBIDDEN);
    credit("DELETE /api/v1/projects/{id}", 403);

    let minted = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/tokens",
                &token,
                Some(serde_json::json!({
                    "name": format!("r2-view-{suffix}"),
                    "project_id": project_id,
                    "permissions": ["view_project"]
                })),
            ))
            .await
            .expect("mint scoped API token"),
    )
    .await;
    let scoped_secret = minted["secret"].as_str().expect("token secret").to_string();
    let create_403 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/projects",
            &scoped_secret,
            Some(serde_json::json!({
                "name": format!("R2 Denied {suffix}"),
                "key": format!("D{}", &suffix.to_string()[..6].to_uppercase())
            })),
        ))
        .await
        .expect("create project with scoped token");
    assert_eq!(create_403.status(), StatusCode::FORBIDDEN);
    credit("POST /api/v1/projects", 403);

    // Case route 4xx docs: non-member 403s, bad query 400, missing case 404 on write verbs.
    let cases_list_400 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/projects/{project_id}/cases?cf=not-json"),
            &token,
            None,
        ))
        .await
        .expect("list cases invalid cf");
    assert_eq!(cases_list_400.status(), StatusCode::BAD_REQUEST);
    credit("GET /api/v1/projects/{project_id}/cases", 400);

    for (method, path, op) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/cases"),
            "GET /api/v1/projects/{project_id}/cases",
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/cases/search"),
            "GET /api/v1/projects/{project_id}/cases/search",
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/cases/{case_id}"),
            "GET /api/v1/projects/{project_id}/cases/{case_id}",
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/cases"),
            "POST /api/v1/projects/{project_id}/cases",
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/cases/{case_id}"),
            "PUT /api/v1/projects/{project_id}/cases/{case_id}",
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/cases/{case_id}"),
            "DELETE /api/v1/projects/{project_id}/cases/{case_id}",
        ),
    ] {
        let body = match method {
            Method::POST => Some(serde_json::json!({ "title": "denied" })),
            Method::PUT => Some(serde_json::json!({ "title": "denied" })),
            _ => None,
        };
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("case op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let missing = uuid::Uuid::new_v4();
    let put_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/cases/{missing}"),
            &token,
            Some(serde_json::json!({ "title": "ghost" })),
        ))
        .await
        .expect("put missing case");
    assert_eq!(put_404.status(), StatusCode::NOT_FOUND);
    credit("PUT /api/v1/projects/{project_id}/cases/{case_id}", 404);
    let del_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/cases/{missing}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing case");
    assert_eq!(del_404.status(), StatusCode::NOT_FOUND);
    credit("DELETE /api/v1/projects/{project_id}/cases/{case_id}", 404);

    // Suite route 4xx docs.
    let suite = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/suites"),
                &token,
                Some(serde_json::json!({ "name": format!("R2 Suite {suffix}") })),
            ))
            .await
            .expect("create suite for 4xx credits"),
    )
    .await;
    let suite_id = suite["id"].as_str().expect("suite id").to_string();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/suites"),
            "GET /api/v1/projects/{project_id}/suites",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/suites/{suite_id}"),
            "GET /api/v1/projects/{project_id}/suites/{suite_id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/suites"),
            "POST /api/v1/projects/{project_id}/suites",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/suites/{suite_id}"),
            "PUT /api/v1/projects/{project_id}/suites/{suite_id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/suites/{suite_id}"),
            "DELETE /api/v1/projects/{project_id}/suites/{suite_id}",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("suite op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let missing_suite = uuid::Uuid::new_v4();
    let missing_project = uuid::Uuid::new_v4();
    let post_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/suites"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("create suite missing project");
    assert_eq!(post_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/suites", 404);

    let put_suite_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/suites/{missing_suite}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("put missing suite");
    assert_eq!(put_suite_404.status(), StatusCode::NOT_FOUND);
    credit("PUT /api/v1/projects/{project_id}/suites/{suite_id}", 404);

    let del_suite_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/suites/{missing_suite}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing suite");
    assert_eq!(del_suite_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/suites/{suite_id}",
        404,
    );

    let del_suite_400 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/suites/{suite_id}?on_nonempty=nope"),
            &token,
            None,
        ))
        .await
        .expect("delete suite bad policy");
    assert_eq!(del_suite_400.status(), StatusCode::BAD_REQUEST);
    credit(
        "DELETE /api/v1/projects/{project_id}/suites/{suite_id}",
        400,
    );

    // Run route 4xx docs (fresh run — earlier R2 run may already be deleted).
    let run4 = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/runs"),
                &token,
                Some(serde_json::json!({
                    "name": format!("R2 Err {suffix}"),
                    "include_all_cases": true
                })),
            ))
            .await
            .expect("create run for 4xx credits"),
    )
    .await;
    let run4_id = run4["run"]["id"].as_str().expect("run id").to_string();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/runs"),
            "GET /api/v1/projects/{project_id}/runs",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/runs/{run4_id}"),
            "GET /api/v1/projects/{project_id}/runs/{run_id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/runs"),
            "POST /api/v1/projects/{project_id}/runs",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/runs/{run4_id}"),
            "PUT /api/v1/projects/{project_id}/runs/{run_id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/runs/{run4_id}"),
            "DELETE /api/v1/projects/{project_id}/runs/{run_id}",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("run op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let missing_run = uuid::Uuid::new_v4();
    let missing_project = uuid::Uuid::new_v4();
    let create_run_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/runs"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("create run missing project");
    assert_eq!(create_run_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/runs", 404);

    let put_run_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/runs/{missing_run}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("put missing run");
    assert_eq!(put_run_404.status(), StatusCode::NOT_FOUND);
    credit("PUT /api/v1/projects/{project_id}/runs/{run_id}", 404);

    let del_run_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/runs/{missing_run}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing run");
    assert_eq!(del_run_404.status(), StatusCode::NOT_FOUND);
    credit("DELETE /api/v1/projects/{project_id}/runs/{run_id}", 404);

    let abandon_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/runs/{missing_run}/abandon"),
            &token,
            Some(serde_json::json!({})),
        ))
        .await
        .expect("abandon missing run");
    assert_eq!(abandon_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/runs/{run_id}/abandon",
        404,
    );

    // Tag route 4xx docs.
    let tag = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/tags"),
                &token,
                Some(serde_json::json!({
                    "name": format!("r2-tag-{suffix}"),
                    "color": "#112233"
                })),
            ))
            .await
            .expect("create tag for 4xx credits"),
    )
    .await;
    let tag_id = tag["id"].as_str().expect("tag id").to_string();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/tags"),
            "GET /api/v1/projects/{project_id}/tags",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/tags/{tag_id}"),
            "GET /api/v1/projects/{project_id}/tags/{tag_id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/tags"),
            "POST /api/v1/projects/{project_id}/tags",
            Some(serde_json::json!({ "name": "denied", "color": "#000" })),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/tags/{tag_id}"),
            "PUT /api/v1/projects/{project_id}/tags/{tag_id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/tags/{tag_id}"),
            "DELETE /api/v1/projects/{project_id}/tags/{tag_id}",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("tag op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let missing_tag = uuid::Uuid::new_v4();
    let missing_project = uuid::Uuid::new_v4();
    let create_tag_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/tags"),
            &token,
            Some(serde_json::json!({ "name": "ghost", "color": "#000" })),
        ))
        .await
        .expect("create tag missing project");
    assert_eq!(create_tag_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/tags", 404);

    let put_tag_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/tags/{missing_tag}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("put missing tag");
    assert_eq!(put_tag_404.status(), StatusCode::NOT_FOUND);
    credit("PUT /api/v1/projects/{project_id}/tags/{tag_id}", 404);

    let del_tag_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/tags/{missing_tag}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing tag");
    assert_eq!(del_tag_404.status(), StatusCode::NOT_FOUND);
    credit("DELETE /api/v1/projects/{project_id}/tags/{tag_id}", 404);

    // Plan route 4xx docs.
    let plan = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/plans"),
                &token,
                Some(serde_json::json!({ "name": format!("R2 Plan {suffix}") })),
            ))
            .await
            .expect("create plan for 4xx credits"),
    )
    .await;
    let plan_id = plan["plan"]["id"].as_str().expect("plan id").to_string();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/plans"),
            "GET /api/v1/projects/{project_id}/plans",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/plans/{plan_id}"),
            "GET /api/v1/projects/{project_id}/plans/{plan_id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/plans"),
            "POST /api/v1/projects/{project_id}/plans",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/plans/{plan_id}"),
            "PUT /api/v1/projects/{project_id}/plans/{plan_id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/plans/{plan_id}"),
            "DELETE /api/v1/projects/{project_id}/plans/{plan_id}",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("plan op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let missing_plan = uuid::Uuid::new_v4();
    let missing_project = uuid::Uuid::new_v4();
    let create_plan_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/plans"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("create plan missing project");
    assert_eq!(create_plan_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/plans", 404);

    let put_plan_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/plans/{missing_plan}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("put missing plan");
    assert_eq!(put_plan_404.status(), StatusCode::NOT_FOUND);
    credit("PUT /api/v1/projects/{project_id}/plans/{plan_id}", 404);

    let del_plan_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/plans/{missing_plan}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing plan");
    assert_eq!(del_plan_404.status(), StatusCode::NOT_FOUND);
    credit("DELETE /api/v1/projects/{project_id}/plans/{plan_id}", 404);

    // Milestone route 4xx docs.
    let ms_name = format!("R2 MS {suffix}");
    let milestone = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/milestones"),
                &token,
                Some(serde_json::json!({ "name": ms_name })),
            ))
            .await
            .expect("create milestone for 4xx credits"),
    )
    .await;
    let milestone_id = milestone["id"].as_str().expect("milestone id").to_string();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/milestones"),
            "GET /api/v1/projects/{project_id}/milestones",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/milestones/{milestone_id}"),
            "GET /api/v1/projects/{project_id}/milestones/{milestone_id}",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/milestones/{milestone_id}/report"),
            "GET /api/v1/projects/{project_id}/milestones/{milestone_id}/report",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/milestones"),
            "POST /api/v1/projects/{project_id}/milestones",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/milestones/{milestone_id}"),
            "PUT /api/v1/projects/{project_id}/milestones/{milestone_id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/milestones/{milestone_id}"),
            "DELETE /api/v1/projects/{project_id}/milestones/{milestone_id}",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("milestone op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let missing_ms = uuid::Uuid::new_v4();
    let missing_project = uuid::Uuid::new_v4();
    let create_ms_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/milestones"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("create milestone missing project");
    assert_eq!(create_ms_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/milestones", 404);

    let create_ms_409 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/milestones"),
            &token,
            Some(serde_json::json!({ "name": ms_name })),
        ))
        .await
        .expect("create milestone name conflict");
    assert_eq!(create_ms_409.status(), StatusCode::CONFLICT);
    credit("POST /api/v1/projects/{project_id}/milestones", 409);

    let other = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/milestones"),
                &token,
                Some(serde_json::json!({ "name": format!("R2 MS other {suffix}") })),
            ))
            .await
            .expect("create second milestone"),
    )
    .await;
    let other_id = other["id"]
        .as_str()
        .expect("other milestone id")
        .to_string();
    let put_ms_409 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/milestones/{other_id}"),
            &token,
            Some(serde_json::json!({ "name": ms_name })),
        ))
        .await
        .expect("put milestone name conflict");
    assert_eq!(put_ms_409.status(), StatusCode::CONFLICT);
    credit(
        "PUT /api/v1/projects/{project_id}/milestones/{milestone_id}",
        409,
    );

    let put_ms_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/milestones/{missing_ms}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("put missing milestone");
    assert_eq!(put_ms_404.status(), StatusCode::NOT_FOUND);
    credit(
        "PUT /api/v1/projects/{project_id}/milestones/{milestone_id}",
        404,
    );

    let del_ms_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/milestones/{missing_ms}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing milestone");
    assert_eq!(del_ms_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/milestones/{milestone_id}",
        404,
    );

    // Campaign route 4xx docs.
    let campaign = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/campaigns"),
                &token,
                Some(serde_json::json!({ "name": format!("R2 Camp {suffix}") })),
            ))
            .await
            .expect("create campaign for 4xx credits"),
    )
    .await;
    let campaign_id = campaign["id"].as_str().expect("campaign id").to_string();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/campaigns"),
            "GET /api/v1/projects/{project_id}/campaigns",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/campaigns/{campaign_id}"),
            "GET /api/v1/projects/{project_id}/campaigns/{campaign_id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/campaigns"),
            "POST /api/v1/projects/{project_id}/campaigns",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/campaigns/{campaign_id}"),
            "PUT /api/v1/projects/{project_id}/campaigns/{campaign_id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/campaigns/{campaign_id}"),
            "DELETE /api/v1/projects/{project_id}/campaigns/{campaign_id}",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("campaign op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let missing_campaign = uuid::Uuid::new_v4();
    let missing_project = uuid::Uuid::new_v4();
    let create_camp_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/campaigns"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("create campaign missing project");
    assert_eq!(create_camp_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/campaigns", 404);

    let put_camp_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/campaigns/{missing_campaign}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("put missing campaign");
    assert_eq!(put_camp_404.status(), StatusCode::NOT_FOUND);
    credit(
        "PUT /api/v1/projects/{project_id}/campaigns/{campaign_id}",
        404,
    );

    let del_camp_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/campaigns/{missing_campaign}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing campaign");
    assert_eq!(del_camp_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/campaigns/{campaign_id}",
        404,
    );

    // Iteration route 4xx docs.
    let camp2 = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/campaigns"),
                &token,
                Some(serde_json::json!({ "name": format!("R2 Camp It {suffix}") })),
            ))
            .await
            .expect("create campaign for iteration 4xx"),
    )
    .await;
    let camp2_id = camp2["id"].as_str().expect("campaign id").to_string();
    let iteration = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/campaigns/{camp2_id}/iterations"),
                &token,
                Some(serde_json::json!({ "name": format!("R2 It {suffix}") })),
            ))
            .await
            .expect("create iteration for 4xx credits"),
    )
    .await;
    let iteration_id = iteration["id"].as_str().expect("iteration id").to_string();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/iterations"),
            "GET /api/v1/projects/{project_id}/iterations",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/campaigns/{camp2_id}/iterations"),
            "GET /api/v1/projects/{project_id}/campaigns/{campaign_id}/iterations",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/iterations/{iteration_id}"),
            "GET /api/v1/projects/{project_id}/iterations/{iteration_id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/iterations"),
            "POST /api/v1/projects/{project_id}/iterations",
            Some(serde_json::json!({
                "campaign_id": camp2_id,
                "name": "denied"
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/campaigns/{camp2_id}/iterations"),
            "POST /api/v1/projects/{project_id}/campaigns/{campaign_id}/iterations",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/iterations/{iteration_id}"),
            "PUT /api/v1/projects/{project_id}/iterations/{iteration_id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/iterations/{iteration_id}"),
            "DELETE /api/v1/projects/{project_id}/iterations/{iteration_id}",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("iteration op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let missing_it = uuid::Uuid::new_v4();
    let missing_camp = uuid::Uuid::new_v4();
    let missing_project = uuid::Uuid::new_v4();
    let create_it_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/iterations"),
            &token,
            Some(serde_json::json!({
                "campaign_id": camp2_id,
                "name": "ghost"
            })),
        ))
        .await
        .expect("create iteration missing project");
    assert_eq!(create_it_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/iterations", 404);

    let create_nested_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/campaigns/{missing_camp}/iterations"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("create iteration missing campaign");
    assert_eq!(create_nested_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/campaigns/{campaign_id}/iterations",
        404,
    );

    let put_it_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/iterations/{missing_it}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("put missing iteration");
    assert_eq!(put_it_404.status(), StatusCode::NOT_FOUND);
    credit(
        "PUT /api/v1/projects/{project_id}/iterations/{iteration_id}",
        404,
    );

    let del_it_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/iterations/{missing_it}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing iteration");
    assert_eq!(del_it_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/iterations/{iteration_id}",
        404,
    );

    // Requirement route 4xx docs.
    let requirement = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/requirements"),
                &token,
                Some(serde_json::json!({ "title": format!("R2 Req {suffix}") })),
            ))
            .await
            .expect("create requirement for 4xx credits"),
    )
    .await;
    let requirement_id = requirement["id"]
        .as_str()
        .expect("requirement id")
        .to_string();
    let ghost_case = uuid::Uuid::new_v4();
    let ghost_req = uuid::Uuid::new_v4();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/requirements"),
            "GET /api/v1/projects/{project_id}/requirements",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/requirements/{requirement_id}"),
            "GET /api/v1/projects/{project_id}/requirements/{id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/requirements"),
            "POST /api/v1/projects/{project_id}/requirements",
            Some(serde_json::json!({ "title": "denied" })),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/requirements/{requirement_id}"),
            "PUT /api/v1/projects/{project_id}/requirements/{id}",
            Some(serde_json::json!({ "title": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/requirements/{requirement_id}"),
            "DELETE /api/v1/projects/{project_id}/requirements/{id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/requirements:link"),
            "POST /api/v1/projects/{project_id}/requirements:link",
            Some(serde_json::json!({
                "case_id": ghost_case,
                "requirement_id": requirement_id
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/requirements:unlink"),
            "POST /api/v1/projects/{project_id}/requirements:unlink",
            Some(serde_json::json!({
                "case_id": ghost_case,
                "requirement_id": requirement_id
            })),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("requirement op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let missing_project = uuid::Uuid::new_v4();
    let create_req_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/requirements"),
            &token,
            Some(serde_json::json!({ "title": "ghost" })),
        ))
        .await
        .expect("create requirement missing project");
    assert_eq!(create_req_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/requirements", 404);

    let put_req_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/requirements/{ghost_req}"),
            &token,
            Some(serde_json::json!({ "title": "ghost" })),
        ))
        .await
        .expect("put missing requirement");
    assert_eq!(put_req_404.status(), StatusCode::NOT_FOUND);
    credit("PUT /api/v1/projects/{project_id}/requirements/{id}", 404);

    let del_req_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/requirements/{ghost_req}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing requirement");
    assert_eq!(del_req_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/requirements/{id}",
        404,
    );

    let link_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/requirements:link"),
            &token,
            Some(serde_json::json!({
                "case_id": ghost_case,
                "requirement_id": requirement_id
            })),
        ))
        .await
        .expect("link missing case");
    assert_eq!(link_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/requirements:link", 404);

    let unlink_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/requirements:unlink"),
            &token,
            Some(serde_json::json!({
                "case_id": ghost_case,
                "requirement_id": requirement_id
            })),
        ))
        .await
        .expect("unlink missing project");
    assert_eq!(unlink_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/requirements:unlink",
        404,
    );

    // Requirement-folder + case-requirements route 4xx docs.
    let folder = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/requirement-folders"),
                &token,
                Some(serde_json::json!({ "name": format!("R2 RF {suffix}") })),
            ))
            .await
            .expect("create requirement folder for 4xx credits"),
    )
    .await;
    let folder_id = folder["id"].as_str().expect("folder id").to_string();
    // Permission check runs before case lookup, so any case id credits 403.
    let case_for_req_id = uuid::Uuid::new_v4();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/requirement-folders"),
            "GET /api/v1/projects/{project_id}/requirement-folders",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/requirement-folders/{folder_id}"),
            "GET /api/v1/projects/{project_id}/requirement-folders/{folder_id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/requirement-folders"),
            "POST /api/v1/projects/{project_id}/requirement-folders",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/requirement-folders/{folder_id}"),
            "PUT /api/v1/projects/{project_id}/requirement-folders/{folder_id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/requirement-folders/{folder_id}"),
            "DELETE /api/v1/projects/{project_id}/requirement-folders/{folder_id}",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/cases/{case_for_req_id}/requirements"),
            "GET /api/v1/projects/{project_id}/cases/{case_id}/requirements",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("requirement-folder op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let missing_folder = uuid::Uuid::new_v4();
    let missing_project = uuid::Uuid::new_v4();
    let create_folder_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/requirement-folders"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("create requirement folder missing project");
    assert_eq!(create_folder_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/requirement-folders",
        404,
    );

    let put_folder_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/requirement-folders/{missing_folder}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("put missing requirement folder");
    assert_eq!(put_folder_404.status(), StatusCode::NOT_FOUND);
    credit(
        "PUT /api/v1/projects/{project_id}/requirement-folders/{folder_id}",
        404,
    );

    let del_folder_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/requirement-folders/{missing_folder}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing requirement folder");
    assert_eq!(del_folder_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/requirement-folders/{folder_id}",
        404,
    );

    let del_folder_400 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!(
                "/api/v1/projects/{project_id}/requirement-folders/{folder_id}?on_nonempty=nope"
            ),
            &token,
            None,
        ))
        .await
        .expect("delete requirement folder bad policy");
    assert_eq!(del_folder_400.status(), StatusCode::BAD_REQUEST);
    credit(
        "DELETE /api/v1/projects/{project_id}/requirement-folders/{folder_id}",
        400,
    );

    // Project custom-field route 4xx docs.
    let cf = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/custom-fields"),
                &token,
                Some(serde_json::json!({
                    "name": format!("R2 CF {suffix}"),
                    "field_type": "text",
                    "key": format!("r2_cf_{suffix}")
                })),
            ))
            .await
            .expect("create custom field for 4xx credits"),
    )
    .await;
    let cf_id = cf["id"].as_str().expect("custom field id").to_string();
    let ghost_field = uuid::Uuid::new_v4();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/custom-fields"),
            "GET /api/v1/projects/{project_id}/custom-fields",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/custom-fields/available"),
            "GET /api/v1/projects/{project_id}/custom-fields/available",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/custom-fields/{cf_id}"),
            "GET /api/v1/projects/{project_id}/custom-fields/{field_id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/custom-fields"),
            "POST /api/v1/projects/{project_id}/custom-fields",
            Some(serde_json::json!({
                "name": "denied",
                "field_type": "text"
            })),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/custom-fields/{cf_id}"),
            "PUT /api/v1/projects/{project_id}/custom-fields/{field_id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/custom-fields/{cf_id}"),
            "DELETE /api/v1/projects/{project_id}/custom-fields/{field_id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/custom-fields/{cf_id}/add"),
            "POST /api/v1/projects/{project_id}/custom-fields/{field_id}/add",
            Some(serde_json::json!({})),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/custom-fields/{cf_id}/override"),
            "PUT /api/v1/projects/{project_id}/custom-fields/{field_id}/override",
            Some(serde_json::json!({ "enabled": true })),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("custom-field op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let missing_project = uuid::Uuid::new_v4();
    let create_cf_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/custom-fields"),
            &token,
            Some(serde_json::json!({
                "name": "ghost",
                "field_type": "text"
            })),
        ))
        .await
        .expect("create custom field missing project");
    assert_eq!(create_cf_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/custom-fields", 404);

    let put_cf_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/custom-fields/{ghost_field}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("put missing custom field");
    assert_eq!(put_cf_404.status(), StatusCode::NOT_FOUND);
    credit(
        "PUT /api/v1/projects/{project_id}/custom-fields/{field_id}",
        404,
    );

    let del_cf_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/custom-fields/{ghost_field}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing custom field");
    assert_eq!(del_cf_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/custom-fields/{field_id}",
        404,
    );

    let add_cf_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/custom-fields/{ghost_field}/add"),
            &token,
            Some(serde_json::json!({})),
        ))
        .await
        .expect("add missing custom field");
    assert_eq!(add_cf_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/custom-fields/{field_id}/add",
        404,
    );

    let override_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/custom-fields/{ghost_field}/override"),
            &token,
            Some(serde_json::json!({ "enabled": true })),
        ))
        .await
        .expect("override missing custom field");
    assert_eq!(override_404.status(), StatusCode::NOT_FOUND);
    credit(
        "PUT /api/v1/projects/{project_id}/custom-fields/{field_id}/override",
        404,
    );

    // Admin option-list route 4xx docs.
    let list_key = format!("r2_ol_{suffix}");
    let option_list = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/admin/lists",
                &token,
                Some(serde_json::json!({
                    "key": list_key,
                    "name": format!("R2 OL {suffix}"),
                    "items": [{ "label": "One", "sort_order": 0 }]
                })),
            ))
            .await
            .expect("create option list for 4xx credits"),
    )
    .await;
    let list_id = option_list["id"].as_str().expect("list id").to_string();
    let item_id = option_list["items"][0]["id"]
        .as_str()
        .expect("item id")
        .to_string();
    let ghost_list = uuid::Uuid::new_v4();
    let ghost_item = uuid::Uuid::new_v4();

    for (method, path, op, body) in [
        (
            Method::GET,
            "/api/v1/admin/lists".to_string(),
            "GET /api/v1/admin/lists",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/admin/lists/{list_id}"),
            "GET /api/v1/admin/lists/{id}",
            None,
        ),
        (
            Method::POST,
            "/api/v1/admin/lists".to_string(),
            "POST /api/v1/admin/lists",
            Some(serde_json::json!({
                "key": "denied",
                "name": "denied"
            })),
        ),
        (
            Method::PUT,
            format!("/api/v1/admin/lists/{list_id}"),
            "PUT /api/v1/admin/lists/{id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/admin/lists/{list_id}"),
            "DELETE /api/v1/admin/lists/{id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/admin/lists/{list_id}/items"),
            "POST /api/v1/admin/lists/{id}/items",
            Some(serde_json::json!({ "label": "denied" })),
        ),
        (
            Method::PUT,
            format!("/api/v1/admin/lists/{list_id}/items/{item_id}"),
            "PUT /api/v1/admin/lists/{id}/items/{item_id}",
            Some(serde_json::json!({ "label": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/admin/lists/{list_id}/items/{item_id}"),
            "DELETE /api/v1/admin/lists/{id}/items/{item_id}",
            None,
        ),
        (
            Method::PUT,
            format!("/api/v1/admin/lists/{list_id}/items/reorder"),
            "PUT /api/v1/admin/lists/{id}/items/reorder",
            Some(serde_json::json!({ "item_ids": [] })),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("option-list op as non-admin");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let create_ol_409 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/lists",
            &token,
            Some(serde_json::json!({
                "key": list_key,
                "name": "dup"
            })),
        ))
        .await
        .expect("create option list key conflict");
    assert_eq!(create_ol_409.status(), StatusCode::CONFLICT);
    credit("POST /api/v1/admin/lists", 409);

    let put_ol_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/admin/lists/{ghost_list}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("put missing option list");
    assert_eq!(put_ol_404.status(), StatusCode::NOT_FOUND);
    credit("PUT /api/v1/admin/lists/{id}", 404);

    let del_ol_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/admin/lists/{ghost_list}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing option list");
    assert_eq!(del_ol_404.status(), StatusCode::NOT_FOUND);
    credit("DELETE /api/v1/admin/lists/{id}", 404);

    let create_item_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/admin/lists/{ghost_list}/items"),
            &token,
            Some(serde_json::json!({ "label": "ghost" })),
        ))
        .await
        .expect("create item missing list");
    assert_eq!(create_item_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/admin/lists/{id}/items", 404);

    let put_item_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/admin/lists/{list_id}/items/{ghost_item}"),
            &token,
            Some(serde_json::json!({ "label": "ghost" })),
        ))
        .await
        .expect("put missing option list item");
    assert_eq!(put_item_404.status(), StatusCode::NOT_FOUND);
    credit("PUT /api/v1/admin/lists/{id}/items/{item_id}", 404);

    let del_item_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/admin/lists/{list_id}/items/{ghost_item}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing option list item");
    assert_eq!(del_item_404.status(), StatusCode::NOT_FOUND);
    credit("DELETE /api/v1/admin/lists/{id}/items/{item_id}", 404);

    let reorder_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/admin/lists/{ghost_list}/items/reorder"),
            &token,
            Some(serde_json::json!({ "item_ids": [] })),
        ))
        .await
        .expect("reorder missing option list");
    assert_eq!(reorder_404.status(), StatusCode::NOT_FOUND);
    credit("PUT /api/v1/admin/lists/{id}/items/reorder", 404);

    // Admin custom-field definition route 4xx docs.
    let admin_cf = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/admin/custom-fields",
                &token,
                Some(serde_json::json!({
                    "key": format!("r2_acf_{suffix}"),
                    "name": format!("R2 Admin CF {suffix}"),
                    "field_type": "text",
                    "entity": "test_case",
                    "scope": "all",
                    "project_ids": []
                })),
            ))
            .await
            .expect("create admin custom field for 4xx credits"),
    )
    .await;
    let admin_cf_id = admin_cf["id"]
        .as_str()
        .or_else(|| admin_cf["field"]["id"].as_str())
        .expect("admin custom field id")
        .to_string();
    let ghost_acf = uuid::Uuid::new_v4();

    for (method, path, op, body) in [
        (
            Method::GET,
            "/api/v1/admin/custom-fields".to_string(),
            "GET /api/v1/admin/custom-fields",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/admin/custom-fields/{admin_cf_id}"),
            "GET /api/v1/admin/custom-fields/{field_id}",
            None,
        ),
        (
            Method::POST,
            "/api/v1/admin/custom-fields".to_string(),
            "POST /api/v1/admin/custom-fields",
            Some(serde_json::json!({
                "key": "denied",
                "name": "denied",
                "field_type": "text",
                "entity": "test_case",
                "scope": "all",
                "project_ids": []
            })),
        ),
        (
            Method::PUT,
            format!("/api/v1/admin/custom-fields/{admin_cf_id}"),
            "PUT /api/v1/admin/custom-fields/{field_id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/admin/custom-fields/{admin_cf_id}"),
            "DELETE /api/v1/admin/custom-fields/{field_id}",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("admin custom-field op as non-admin");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let put_acf_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/admin/custom-fields/{ghost_acf}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("put missing admin custom field");
    assert_eq!(put_acf_404.status(), StatusCode::NOT_FOUND);
    credit("PUT /api/v1/admin/custom-fields/{field_id}", 404);

    let del_acf_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/admin/custom-fields/{ghost_acf}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing admin custom field");
    assert_eq!(del_acf_404.status(), StatusCode::NOT_FOUND);
    credit("DELETE /api/v1/admin/custom-fields/{field_id}", 404);

    // Outbound webhook route 4xx docs.
    let owh = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/outbound-webhooks"),
                &token,
                Some(serde_json::json!({
                    "name": format!("R2 OWH {suffix}"),
                    "url": "https://example.com/vulyk-r2-hook",
                    "events": ["case.created"],
                    "format": "generic",
                    "enabled": true
                })),
            ))
            .await
            .expect("create outbound webhook for 4xx credits"),
    )
    .await;
    let owh_id = owh["endpoint"]["id"]
        .as_str()
        .or_else(|| owh["id"].as_str())
        .expect("outbound webhook id")
        .to_string();
    let ghost_owh = uuid::Uuid::new_v4();
    let ghost_delivery = uuid::Uuid::new_v4();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/outbound-webhooks"),
            "GET /api/v1/projects/{project_id}/outbound-webhooks",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/outbound-webhooks/{owh_id}"),
            "GET /api/v1/projects/{project_id}/outbound-webhooks/{id}",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/outbound-webhooks/{owh_id}/deliveries"),
            "GET /api/v1/projects/{project_id}/outbound-webhooks/{id}/deliveries",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/outbound-webhooks"),
            "POST /api/v1/projects/{project_id}/outbound-webhooks",
            Some(serde_json::json!({
                "name": "denied",
                "url": "https://example.com/denied",
                "events": ["case.created"],
                "format": "generic",
                "enabled": true
            })),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/outbound-webhooks/{owh_id}"),
            "PUT /api/v1/projects/{project_id}/outbound-webhooks/{id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/outbound-webhooks/{owh_id}"),
            "DELETE /api/v1/projects/{project_id}/outbound-webhooks/{id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/outbound-webhooks/{owh_id}/test"),
            "POST /api/v1/projects/{project_id}/outbound-webhooks/{id}/test",
            None,
        ),
        (
            Method::POST,
            format!(
                "/api/v1/projects/{project_id}/outbound-webhooks/deliveries/{ghost_delivery}/redeliver"
            ),
            "POST /api/v1/projects/{project_id}/outbound-webhooks/deliveries/{delivery_id}/redeliver",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("outbound webhook op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let missing_project = uuid::Uuid::new_v4();
    let create_owh_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/outbound-webhooks"),
            &token,
            Some(serde_json::json!({
                "name": "ghost",
                "url": "https://example.com/ghost",
                "events": ["case.created"],
                "format": "generic",
                "enabled": true
            })),
        ))
        .await
        .expect("create outbound webhook missing project");
    assert_eq!(create_owh_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/outbound-webhooks", 404);

    let put_owh_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/outbound-webhooks/{ghost_owh}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("put missing outbound webhook");
    assert_eq!(put_owh_404.status(), StatusCode::NOT_FOUND);
    credit(
        "PUT /api/v1/projects/{project_id}/outbound-webhooks/{id}",
        404,
    );

    let del_owh_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/outbound-webhooks/{ghost_owh}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing outbound webhook");
    assert_eq!(del_owh_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/outbound-webhooks/{id}",
        404,
    );

    let test_owh_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/outbound-webhooks/{ghost_owh}/test"),
            &token,
            None,
        ))
        .await
        .expect("test missing outbound webhook");
    assert_eq!(test_owh_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/outbound-webhooks/{id}/test",
        404,
    );

    let redeliver_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!(
                "/api/v1/projects/{project_id}/outbound-webhooks/deliveries/{ghost_delivery}/redeliver"
            ),
            &token,
            None,
        ))
        .await
        .expect("redeliver missing delivery");
    assert_eq!(redeliver_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/outbound-webhooks/deliveries/{delivery_id}/redeliver",
        404,
    );

    // Defect route 4xx docs.
    let ghost_defect = uuid::Uuid::new_v4();
    let ghost_integration = uuid::Uuid::new_v4();
    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/defects"),
            "GET /api/v1/projects/{project_id}/defects",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/defects/{ghost_defect}"),
            "GET /api/v1/projects/{project_id}/defects/{defect_id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/defects"),
            "POST /api/v1/projects/{project_id}/defects",
            Some(serde_json::json!({
                "title": "denied",
                "integration_id": ghost_integration
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/defects:link"),
            "POST /api/v1/projects/{project_id}/defects:link",
            Some(serde_json::json!({
                "title": "denied",
                "external_key": "BUG-DENIED"
            })),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/defects/{ghost_defect}"),
            "PUT /api/v1/projects/{project_id}/defects/{defect_id}",
            Some(serde_json::json!({ "title": "denied" })),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("defect op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let create_defect_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/defects"),
            &token,
            Some(serde_json::json!({
                "title": "ghost",
                "integration_id": ghost_integration
            })),
        ))
        .await
        .expect("create defect missing integration");
    assert_eq!(create_defect_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/defects", 404);

    let defect_integration = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/integrations"),
                &token,
                Some(serde_json::json!({
                    "kind": "openproject",
                    "name": format!("R2 Defects {suffix}"),
                    "base_url": "https://openproject.example.test",
                    "config": { "project_id": "1" },
                    "secrets": { "api_token": "fixture-not-real" }
                })),
            ))
            .await
            .expect("create integration for defect link 4xx"),
    )
    .await;
    let defect_integration_id = defect_integration["id"]
        .as_str()
        .expect("defect integration id")
        .to_string();
    let link_key = format!("BUG-R2-{suffix}");
    let link_body = serde_json::json!({
        "integration_id": defect_integration_id,
        "title": "Linked defect",
        "external_key": link_key,
        "external_url": format!("https://example.test/{link_key}")
    });
    let linked = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/defects:link"),
                &token,
                Some(link_body.clone()),
            ))
            .await
            .expect("link defect for 409 credit"),
    )
    .await;
    let defect_id = linked["id"].as_str().expect("defect id").to_string();

    let link_409 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/defects:link"),
            &token,
            Some(link_body),
        ))
        .await
        .expect("link defect key conflict");
    assert_eq!(link_409.status(), StatusCode::CONFLICT);
    credit("POST /api/v1/projects/{project_id}/defects:link", 409);

    let missing_project = uuid::Uuid::new_v4();
    let link_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/defects:link"),
            &token,
            Some(serde_json::json!({
                "title": "ghost",
                "external_key": "BUG-GHOST"
            })),
        ))
        .await
        .expect("link defect missing project");
    assert_eq!(link_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/defects:link", 404);

    let put_defect_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/defects/{ghost_defect}"),
            &token,
            Some(serde_json::json!({ "title": "ghost" })),
        ))
        .await
        .expect("put missing defect");
    assert_eq!(put_defect_404.status(), StatusCode::NOT_FOUND);
    credit("PUT /api/v1/projects/{project_id}/defects/{defect_id}", 404);

    // Touch linked defect so the id is used (and keep create path lean).
    let _ = defect_id;

    // Integration route 4xx docs.
    let integ = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/integrations"),
                &token,
                Some(serde_json::json!({
                    "kind": "openproject",
                    "name": format!("R2 Integ {suffix}"),
                    "base_url": "https://openproject.example.test",
                    "config": {
                        "project_id": "1",
                        "fixture_requirements": []
                    },
                    "secrets": { "api_token": "fixture-not-real" }
                })),
            ))
            .await
            .expect("create integration for 4xx credits"),
    )
    .await;
    let integ_id = integ["id"].as_str().expect("integration id").to_string();
    let ghost_integ = uuid::Uuid::new_v4();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/integrations"),
            "GET /api/v1/projects/{project_id}/integrations",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/integrations/{integ_id}"),
            "GET /api/v1/projects/{project_id}/integrations/{id}",
            None,
        ),
        (
            Method::GET,
            format!(
                "/api/v1/projects/{project_id}/integrations/{integ_id}/requirements:search?q=x"
            ),
            "GET /api/v1/projects/{project_id}/integrations/{id}/requirements:search",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/integrations"),
            "POST /api/v1/projects/{project_id}/integrations",
            Some(serde_json::json!({
                "kind": "openproject",
                "name": "denied",
                "base_url": "https://example.test",
                "config": {},
                "secrets": {}
            })),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/integrations/{integ_id}"),
            "PUT /api/v1/projects/{project_id}/integrations/{id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/integrations/{integ_id}"),
            "DELETE /api/v1/projects/{project_id}/integrations/{id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/integrations/{integ_id}/requirements:import"),
            "POST /api/v1/projects/{project_id}/integrations/{id}/requirements:import",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("integration op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let missing_project = uuid::Uuid::new_v4();
    let create_integ_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/integrations"),
            &token,
            Some(serde_json::json!({
                "kind": "openproject",
                "name": "ghost",
                "base_url": "https://example.test",
                "config": {},
                "secrets": {}
            })),
        ))
        .await
        .expect("create integration missing project");
    assert_eq!(create_integ_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/integrations", 404);

    let put_integ_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/integrations/{ghost_integ}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("put missing integration");
    assert_eq!(put_integ_404.status(), StatusCode::NOT_FOUND);
    credit("PUT /api/v1/projects/{project_id}/integrations/{id}", 404);

    let del_integ_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/integrations/{ghost_integ}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing integration");
    assert_eq!(del_integ_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/integrations/{id}",
        404,
    );

    let import_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/integrations/{ghost_integ}/requirements:import"),
            &token,
            None,
        ))
        .await
        .expect("import missing integration");
    assert_eq!(import_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/integrations/{id}/requirements:import",
        404,
    );

    // Dataset route 4xx docs.
    let ds = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/datasets"),
                &token,
                Some(serde_json::json!({
                    "name": format!("R2 DS {suffix}"),
                    "parameters": [{ "name": "browser" }],
                    "rows": [{ "label": "Chrome", "values": { "browser": "Chrome" } }]
                })),
            ))
            .await
            .expect("create dataset for 4xx credits"),
    )
    .await;
    let ds_id = ds["id"].as_str().expect("dataset id").to_string();
    let ghost_ds = uuid::Uuid::new_v4();
    let ghost_case = uuid::Uuid::new_v4();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/datasets"),
            "GET /api/v1/projects/{project_id}/datasets",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/datasets/{ds_id}"),
            "GET /api/v1/projects/{project_id}/datasets/{dataset_id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/datasets"),
            "POST /api/v1/projects/{project_id}/datasets",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/datasets/{ds_id}"),
            "PUT /api/v1/projects/{project_id}/datasets/{dataset_id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/datasets/{ds_id}"),
            "DELETE /api/v1/projects/{project_id}/datasets/{dataset_id}",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/cases/{ghost_case}/dataset"),
            "GET /api/v1/projects/{project_id}/cases/{case_id}/dataset",
            None,
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/cases/{ghost_case}/dataset"),
            "PUT /api/v1/projects/{project_id}/cases/{case_id}/dataset",
            Some(serde_json::json!({ "dataset_id": ds_id })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/cases/{ghost_case}/dataset"),
            "DELETE /api/v1/projects/{project_id}/cases/{case_id}/dataset",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("dataset op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let missing_project = uuid::Uuid::new_v4();
    let create_ds_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/datasets"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("create dataset missing project");
    assert_eq!(create_ds_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/datasets", 404);

    let put_ds_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/datasets/{ghost_ds}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("put missing dataset");
    assert_eq!(put_ds_404.status(), StatusCode::NOT_FOUND);
    credit(
        "PUT /api/v1/projects/{project_id}/datasets/{dataset_id}",
        404,
    );

    let del_ds_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/datasets/{ghost_ds}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing dataset");
    assert_eq!(del_ds_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/datasets/{dataset_id}",
        404,
    );

    let get_case_ds_400 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/projects/{project_id}/cases/{ghost_case}/dataset"),
            &token,
            None,
        ))
        .await
        .expect("get case dataset missing case");
    assert_eq!(get_case_ds_400.status(), StatusCode::BAD_REQUEST);
    credit(
        "GET /api/v1/projects/{project_id}/cases/{case_id}/dataset",
        400,
    );

    let case_for_ds = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/cases"),
                &token,
                Some(serde_json::json!({
                    "title": format!("R2 DS Case {suffix}")
                })),
            ))
            .await
            .expect("create case for dataset bind 404"),
    )
    .await;
    let case_for_ds_id = case_for_ds["case"]["id"]
        .as_str()
        .expect("case id")
        .to_string();
    let bind_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/cases/{case_for_ds_id}/dataset"),
            &token,
            Some(serde_json::json!({ "dataset_id": ghost_ds })),
        ))
        .await
        .expect("bind missing dataset");
    assert_eq!(bind_404.status(), StatusCode::NOT_FOUND);
    credit(
        "PUT /api/v1/projects/{project_id}/cases/{case_id}/dataset",
        404,
    );

    let unbind_400 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/cases/{ghost_case}/dataset"),
            &token,
            None,
        ))
        .await
        .expect("unbind case dataset missing case");
    assert_eq!(unbind_400.status(), StatusCode::BAD_REQUEST);
    credit(
        "DELETE /api/v1/projects/{project_id}/cases/{case_id}/dataset",
        400,
    );

    // Configuration route 4xx docs.
    let cfg_group = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/configuration-groups"),
                &token,
                Some(serde_json::json!({ "name": format!("R2 CG {suffix}") })),
            ))
            .await
            .expect("create configuration group for 4xx credits"),
    )
    .await;
    let cfg_group_id = cfg_group["id"].as_str().expect("group id").to_string();
    let cfg = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!(
                    "/api/v1/projects/{project_id}/configuration-groups/{cfg_group_id}/configurations"
                ),
                &token,
                Some(serde_json::json!({
                    "name": format!("R2 Cfg {suffix}"),
                    "variables": { "k": "v" }
                })),
            ))
            .await
            .expect("create configuration for 4xx credits"),
    )
    .await;
    let cfg_id = cfg["id"].as_str().expect("configuration id").to_string();
    let ghost_group = uuid::Uuid::new_v4();
    let ghost_cfg = uuid::Uuid::new_v4();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/configuration-groups"),
            "GET /api/v1/projects/{project_id}/configuration-groups",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/configuration-groups/{cfg_group_id}"),
            "GET /api/v1/projects/{project_id}/configuration-groups/{group_id}",
            None,
        ),
        (
            Method::GET,
            format!(
                "/api/v1/projects/{project_id}/configuration-groups/{cfg_group_id}/configurations"
            ),
            "GET /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations",
            None,
        ),
        (
            Method::GET,
            format!(
                "/api/v1/projects/{project_id}/configuration-groups/{cfg_group_id}/configurations/{cfg_id}"
            ),
            "GET /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id}",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/runs/{run4_id}/configurations"),
            "GET /api/v1/projects/{project_id}/runs/{run_id}/configurations",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/configuration-groups"),
            "POST /api/v1/projects/{project_id}/configuration-groups",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/configuration-groups/{cfg_group_id}"),
            "PUT /api/v1/projects/{project_id}/configuration-groups/{group_id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/configuration-groups/{cfg_group_id}"),
            "DELETE /api/v1/projects/{project_id}/configuration-groups/{group_id}",
            None,
        ),
        (
            Method::POST,
            format!(
                "/api/v1/projects/{project_id}/configuration-groups/{cfg_group_id}/configurations"
            ),
            "POST /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::PUT,
            format!(
                "/api/v1/projects/{project_id}/configuration-groups/{cfg_group_id}/configurations/{cfg_id}"
            ),
            "PUT /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!(
                "/api/v1/projects/{project_id}/configuration-groups/{cfg_group_id}/configurations/{cfg_id}"
            ),
            "DELETE /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id}",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("configuration op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let missing_project = uuid::Uuid::new_v4();
    let create_group_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/configuration-groups"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("create configuration group missing project");
    assert_eq!(create_group_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/configuration-groups",
        404,
    );

    let put_group_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/configuration-groups/{ghost_group}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("put missing configuration group");
    assert_eq!(put_group_404.status(), StatusCode::NOT_FOUND);
    credit(
        "PUT /api/v1/projects/{project_id}/configuration-groups/{group_id}",
        404,
    );

    let del_group_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/configuration-groups/{ghost_group}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing configuration group");
    assert_eq!(del_group_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/configuration-groups/{group_id}",
        404,
    );

    let create_cfg_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!(
                "/api/v1/projects/{project_id}/configuration-groups/{ghost_group}/configurations"
            ),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("create configuration missing group");
    assert_eq!(create_cfg_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations",
        404,
    );

    let put_cfg_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!(
                "/api/v1/projects/{project_id}/configuration-groups/{cfg_group_id}/configurations/{ghost_cfg}"
            ),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("put missing configuration");
    assert_eq!(put_cfg_404.status(), StatusCode::NOT_FOUND);
    credit(
        "PUT /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id}",
        404,
    );

    let del_cfg_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!(
                "/api/v1/projects/{project_id}/configuration-groups/{cfg_group_id}/configurations/{ghost_cfg}"
            ),
            &token,
            None,
        ))
        .await
        .expect("delete missing configuration");
    assert_eq!(del_cfg_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id}",
        404,
    );

    // Case sub-route 4xx docs (similar/versions/results/bulk/custom-fields).
    let case_sub = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/cases"),
                &token,
                Some(serde_json::json!({
                    "title": format!("R2 Case Sub {suffix}")
                })),
            ))
            .await
            .expect("create case for sub-route 4xx"),
    )
    .await;
    let case_sub_id = case_sub["case"]["id"]
        .as_str()
        .expect("case id")
        .to_string();
    let ghost_case_sub = uuid::Uuid::new_v4();
    let ghost_field = uuid::Uuid::new_v4();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/cases/{case_sub_id}/similar"),
            "GET /api/v1/projects/{project_id}/cases/{case_id}/similar",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/cases/{case_sub_id}/versions"),
            "GET /api/v1/projects/{project_id}/cases/{case_id}/versions",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/cases/{case_sub_id}/versions/1"),
            "GET /api/v1/projects/{project_id}/cases/{case_id}/versions/{version}",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/cases/{case_sub_id}/results"),
            "GET /api/v1/projects/{project_id}/cases/{case_id}/results",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/cases/{case_sub_id}/results"),
            "GET /api/v1/cases/{case_id}/results",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/cases/bulk"),
            "POST /api/v1/projects/{project_id}/cases/bulk",
            Some(serde_json::json!({
                "action": "delete",
                "case_ids": [case_sub_id]
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/cases/{case_sub_id}/custom-fields"),
            "POST /api/v1/projects/{project_id}/cases/{case_id}/custom-fields",
            Some(serde_json::json!([{
                "field_id": ghost_field,
                "value": "x"
            }])),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("case sub-route op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let missing_project = uuid::Uuid::new_v4();
    let bulk_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/cases/bulk"),
            &token,
            Some(serde_json::json!({
                "action": "delete",
                "case_ids": [case_sub_id]
            })),
        ))
        .await
        .expect("bulk cases missing project");
    assert_eq!(bulk_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/cases/bulk", 404);

    let cf_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/cases/{ghost_case_sub}/custom-fields"),
            &token,
            Some(serde_json::json!([{
                "field_id": ghost_field,
                "value": "x"
            }])),
        ))
        .await
        .expect("set custom fields missing case");
    assert_eq!(cf_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/cases/{case_id}/custom-fields",
        404,
    );

    let cf_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/cases/{case_sub_id}/custom-fields"),
            &token,
            Some(serde_json::json!([{
                "field_id": ghost_field,
                "value": "x"
            }])),
        ))
        .await
        .expect("set custom fields unknown field");
    assert_eq!(cf_400.status(), StatusCode::BAD_REQUEST);
    credit(
        "POST /api/v1/projects/{project_id}/cases/{case_id}/custom-fields",
        400,
    );

    // Executions / suites-runs / iteration dashboard 4xx docs.
    let camp_ex = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/campaigns"),
                &token,
                Some(serde_json::json!({ "name": format!("R2 Exec {suffix}") })),
            ))
            .await
            .expect("create campaign for executions 4xx"),
    )
    .await;
    let camp_ex_id = camp_ex["id"].as_str().expect("campaign id").to_string();
    let it_ex = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/campaigns/{camp_ex_id}/iterations"),
                &token,
                Some(serde_json::json!({ "name": format!("R2 Exec It {suffix}") })),
            ))
            .await
            .expect("create iteration for executions 4xx"),
    )
    .await;
    let it_ex_id = it_ex["id"].as_str().expect("iteration id").to_string();

    let ingest_ex = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/ingest"),
                &token,
                Some(serde_json::json!({
                    "format": "junit",
                    "content": "<?xml version=\"1.0\"?><testsuite name=\"ex\" tests=\"1\"><testcase classname=\"t\" name=\"ok\" time=\"0.01\"/></testsuite>",
                    "campaign": format!("R2 Exec Camp {suffix}"),
                    "iteration": format!("R2 Exec It Ingest {suffix}"),
                    "run_name": format!("R2 Exec Suite {suffix}"),
                    "created_by_name": "coverage"
                })),
            ))
            .await
            .expect("pipeline ingest for suites-runs 4xx"),
    )
    .await;
    let suite_ex_id = ingest_ex["run_id"]
        .as_str()
        .expect("suite run id")
        .to_string();

    let manual_run = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/runs"),
                &token,
                Some(serde_json::json!({
                    "name": format!("R2 Manual Suite Probe {suffix}"),
                    "include_all_cases": true
                })),
            ))
            .await
            .expect("create manual run for suites-runs 400"),
    )
    .await;
    let manual_run_id = manual_run["run"]["id"]
        .as_str()
        .expect("manual run id")
        .to_string();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/executions/tree"),
            "GET /api/v1/projects/{project_id}/executions/tree",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/iterations/{it_ex_id}/dashboard"),
            "GET /api/v1/projects/{project_id}/iterations/{iteration_id}/dashboard",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/iterations/{it_ex_id}/items"),
            "GET /api/v1/projects/{project_id}/iterations/{iteration_id}/items",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/iterations/{it_ex_id}/suites"),
            "GET /api/v1/projects/{project_id}/iterations/{iteration_id}/suites",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/cases/{case_sub_id}/executions"),
            "GET /api/v1/projects/{project_id}/cases/{case_id}/executions",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/suites-runs/{suite_ex_id}/results"),
            "GET /api/v1/projects/{project_id}/suites-runs/{run_id}/results",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/suites-runs/{suite_ex_id}"),
            "POST /api/v1/projects/{project_id}/suites-runs/{run_id}",
            None,
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/suites-runs/{suite_ex_id}"),
            "DELETE /api/v1/projects/{project_id}/suites-runs/{run_id}",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("executions op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let ghost_run = uuid::Uuid::new_v4();
    let suite_post_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/suites-runs/{ghost_run}"),
            &token,
            None,
        ))
        .await
        .expect("rerun missing suite run");
    assert_eq!(suite_post_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/suites-runs/{run_id}",
        404,
    );

    let suite_del_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/suites-runs/{ghost_run}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing suite run");
    assert_eq!(suite_del_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/suites-runs/{run_id}",
        404,
    );

    let suite_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/suites-runs/{manual_run_id}"),
            &token,
            None,
        ))
        .await
        .expect("rerun non-automated run");
    assert_eq!(suite_400.status(), StatusCode::BAD_REQUEST);
    credit(
        "POST /api/v1/projects/{project_id}/suites-runs/{run_id}",
        400,
    );

    // Run items / results / global-by-id 4xx docs.
    let run_items = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/runs"),
                &token,
                Some(serde_json::json!({
                    "name": format!("R2 Items {suffix}"),
                    "include_all_cases": true
                })),
            ))
            .await
            .expect("create run for items/results 4xx"),
    )
    .await;
    let run_items_id = run_items["run"]["id"].as_str().expect("run id").to_string();
    let items_page = read_json(
        app.clone()
            .oneshot(json_request(
                Method::GET,
                format!("/api/v1/projects/{project_id}/runs/{run_items_id}/items"),
                &token,
                None,
            ))
            .await
            .expect("list run items for 4xx"),
    )
    .await;
    let item_4xx_id = items_page["items"][0]["item"]["id"]
        .as_str()
        .or_else(|| items_page["items"][0]["id"].as_str())
        .expect("run item id")
        .to_string();
    let ghost_item = uuid::Uuid::new_v4();
    let ghost_run_items = uuid::Uuid::new_v4();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/runs/{run_items_id}/items"),
            "GET /api/v1/projects/{project_id}/runs/{run_id}/items",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/runs/{run_items_id}/items/{item_4xx_id}"),
            "GET /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}",
            None,
        ),
        (
            Method::GET,
            format!(
                "/api/v1/projects/{project_id}/runs/{run_items_id}/items/{item_4xx_id}/results"
            ),
            "GET /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}/results",
            None,
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/runs/{run_items_id}/items/{item_4xx_id}"),
            "PUT /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}",
            Some(serde_json::json!({ "status": "Passed" })),
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/runs/{run_items_id}/results"),
            "GET /api/v1/projects/{project_id}/runs/{run_id}/results",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/runs/{run_items_id}/results/history"),
            "GET /api/v1/projects/{project_id}/runs/{run_id}/results/history",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/runs/{run_items_id}/results"),
            "POST /api/v1/projects/{project_id}/runs/{run_id}/results",
            Some(serde_json::json!({
                "results": [{ "status": "passed", "case_key": "NOPE" }]
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/runs/{run_items_id}/results/execute"),
            "POST /api/v1/projects/{project_id}/runs/{run_id}/results/execute",
            Some(serde_json::json!({
                "case_id": case_sub_id,
                "status": "Passed"
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/runs/{run_items_id}/trigger"),
            "POST /api/v1/projects/{project_id}/runs/{run_id}/trigger",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/runs/{run_items_id}"),
            "GET /api/v1/runs/{id}",
            None,
        ),
        (
            Method::PUT,
            format!("/api/v1/runs/{run_items_id}"),
            "PUT /api/v1/runs/{id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/runs/{run_items_id}"),
            "DELETE /api/v1/runs/{id}",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/runs/{run_items_id}/results"),
            "GET /api/v1/runs/{id}/results",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("run items/results op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let put_item_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/runs/{run_items_id}/items/{ghost_item}"),
            &token,
            Some(serde_json::json!({ "status": "Passed" })),
        ))
        .await
        .expect("update missing run item");
    assert_eq!(put_item_404.status(), StatusCode::NOT_FOUND);
    credit(
        "PUT /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}",
        404,
    );

    let post_results_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/runs/{ghost_run_items}/results"),
            &token,
            Some(serde_json::json!({
                "results": [{ "status": "passed" }]
            })),
        ))
        .await
        .expect("ingest results missing run");
    assert_eq!(post_results_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/runs/{run_id}/results",
        404,
    );

    let execute_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/runs/{ghost_run_items}/results/execute"),
            &token,
            Some(serde_json::json!({
                "case_id": case_sub_id,
                "status": "Passed"
            })),
        ))
        .await
        .expect("execute result missing run");
    assert_eq!(execute_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/runs/{run_id}/results/execute",
        404,
    );

    let trigger_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/runs/{ghost_run_items}/trigger"),
            &token,
            None,
        ))
        .await
        .expect("trigger missing run");
    assert_eq!(trigger_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/runs/{run_id}/trigger",
        404,
    );

    let put_global_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/runs/{ghost_run_items}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("update global missing run");
    assert_eq!(put_global_404.status(), StatusCode::NOT_FOUND);
    credit("PUT /api/v1/runs/{id}", 404);

    let del_global_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/runs/{ghost_run_items}"),
            &token,
            None,
        ))
        .await
        .expect("delete global missing run");
    assert_eq!(del_global_404.status(), StatusCode::NOT_FOUND);
    credit("DELETE /api/v1/runs/{id}", 404);

    // Attachments + memberships 4xx docs.
    let attach = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/attachments"),
                &token,
                Some(serde_json::json!({
                    "entity_type": "case",
                    "entity_id": case_sub_id,
                    "filename": "note.txt",
                    "content_type": "text/plain",
                    "content_base64": "aGVsbG8="
                })),
            ))
            .await
            .expect("create attachment for 4xx"),
    )
    .await;
    let attachment_id = attach["id"].as_str().expect("attachment id").to_string();
    let ghost_attachment = uuid::Uuid::new_v4();
    let ghost_membership = uuid::Uuid::new_v4();
    let ghost_user = uuid::Uuid::new_v4();
    let missing_project = uuid::Uuid::new_v4();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/attachments"),
            "GET /api/v1/projects/{project_id}/attachments",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/attachments"),
            "POST /api/v1/projects/{project_id}/attachments",
            Some(serde_json::json!({
                "entity_type": "case",
                "entity_id": case_sub_id,
                "filename": "denied.txt",
                "content_type": "text/plain",
                "content_base64": "YQ=="
            })),
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/attachments/{attachment_id}"),
            "GET /api/v1/projects/{project_id}/attachments/{attachment_id}",
            None,
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/attachments/{attachment_id}"),
            "DELETE /api/v1/projects/{project_id}/attachments/{attachment_id}",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/memberships"),
            "GET /api/v1/projects/{project_id}/memberships",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/memberships"),
            "POST /api/v1/projects/{project_id}/memberships",
            Some(serde_json::json!({
                "user_id": ghost_user,
                "role": "viewer"
            })),
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/memberships/{ghost_membership}"),
            "PUT /api/v1/projects/{project_id}/memberships/{membership_id}",
            Some(serde_json::json!({ "role": "viewer" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/memberships/{ghost_membership}"),
            "DELETE /api/v1/projects/{project_id}/memberships/{membership_id}",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("attachment/membership op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let create_attach_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/attachments"),
            &token,
            Some(serde_json::json!({
                "entity_type": "case",
                "entity_id": case_sub_id,
                "filename": "ghost.txt",
                "content_type": "text/plain",
                "content_base64": "YQ=="
            })),
        ))
        .await
        .expect("create attachment missing project");
    assert_eq!(create_attach_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/attachments", 404);

    let del_attach_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/attachments/{ghost_attachment}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing attachment");
    assert_eq!(del_attach_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/attachments/{attachment_id}",
        404,
    );

    let upsert_mem_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/memberships"),
            &token,
            Some(serde_json::json!({
                "user_id": ghost_user,
                "role": "viewer"
            })),
        ))
        .await
        .expect("upsert membership missing user");
    assert_eq!(upsert_mem_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/memberships", 404);

    let put_mem_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/memberships/{ghost_membership}"),
            &token,
            Some(serde_json::json!({ "role": "viewer" })),
        ))
        .await
        .expect("update missing membership");
    assert_eq!(put_mem_404.status(), StatusCode::NOT_FOUND);
    credit(
        "PUT /api/v1/projects/{project_id}/memberships/{membership_id}",
        404,
    );

    let del_mem_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/memberships/{ghost_membership}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing membership");
    assert_eq!(del_mem_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/memberships/{membership_id}",
        404,
    );

    // Reports 4xx docs (ViewReports gated).
    for (path, op) in [
        (
            format!("/api/v1/projects/{project_id}/reports/dashboard"),
            "GET /api/v1/projects/{project_id}/reports/dashboard",
        ),
        (
            format!("/api/v1/projects/{project_id}/reports/coverage"),
            "GET /api/v1/projects/{project_id}/reports/coverage",
        ),
        (
            format!("/api/v1/projects/{project_id}/reports/coverage/detail"),
            "GET /api/v1/projects/{project_id}/reports/coverage/detail",
        ),
        (
            format!("/api/v1/projects/{project_id}/reports/trends"),
            "GET /api/v1/projects/{project_id}/reports/trends",
        ),
        (
            format!("/api/v1/projects/{project_id}/reports/flaky"),
            "GET /api/v1/projects/{project_id}/reports/flaky",
        ),
        (
            format!("/api/v1/projects/{project_id}/reports/categories"),
            "GET /api/v1/projects/{project_id}/reports/categories",
        ),
        (
            format!("/api/v1/projects/{project_id}/reports/clusters"),
            "GET /api/v1/projects/{project_id}/reports/clusters",
        ),
        (
            format!("/api/v1/projects/{project_id}/reports/category-rules"),
            "GET /api/v1/projects/{project_id}/reports/category-rules",
        ),
        (
            format!("/api/v1/projects/{project_id}/reports/runs/{run_items_id}"),
            "GET /api/v1/projects/{project_id}/reports/runs/{run_id}",
        ),
        (
            format!("/api/v1/projects/{project_id}/reports/runs/{run_items_id}/summary"),
            "GET /api/v1/projects/{project_id}/reports/runs/{run_id}/summary",
        ),
        (
            format!("/api/v1/projects/{project_id}/reports/runs/{run_items_id}/results"),
            "GET /api/v1/projects/{project_id}/reports/runs/{run_id}/results",
        ),
        (
            format!("/api/v1/projects/{project_id}/reports/runs/{run_items_id}/groups"),
            "GET /api/v1/projects/{project_id}/reports/runs/{run_id}/groups",
        ),
        (
            format!("/api/v1/projects/{project_id}/reports/runs/{run_items_id}/timeline"),
            "GET /api/v1/projects/{project_id}/reports/runs/{run_id}/timeline",
        ),
        (
            format!(
                "/api/v1/projects/{project_id}/reports/runs/{run_items_id}/cases/{case_sub_id}"
            ),
            "GET /api/v1/projects/{project_id}/reports/runs/{run_id}/cases/{case_id}",
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(Method::GET, path, &member_token, None))
            .await
            .expect("report op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    {
        let op = "PUT /api/v1/projects/{project_id}/reports/category-rules";
        let resp = app
            .clone()
            .oneshot(json_request(
                Method::PUT,
                format!("/api/v1/projects/{project_id}/reports/category-rules"),
                &member_token,
                Some(serde_json::json!({ "rules": [] })),
            ))
            .await
            .expect("put category-rules as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);

        let missing = uuid::Uuid::new_v4();
        let resp_404 = app
            .clone()
            .oneshot(json_request(
                Method::PUT,
                format!("/api/v1/projects/{missing}/reports/category-rules"),
                &token,
                Some(serde_json::json!({ "rules": [] })),
            ))
            .await
            .expect("put category-rules missing project");
        assert_eq!(resp_404.status(), StatusCode::NOT_FOUND, "{op} 404");
        credit(op, 404);
    }

    {
        let op = "POST /api/v1/projects/{project_id}/reports/runs/{run_id}/classify-by-signature";
        let body = serde_json::json!({
            "signature": "sig",
            "category": "Known flake"
        });
        let resp = app
            .clone()
            .oneshot(json_request(
                Method::POST,
                format!(
                    "/api/v1/projects/{project_id}/reports/runs/{run_items_id}/classify-by-signature"
                ),
                &member_token,
                Some(body.clone()),
            ))
            .await
            .expect("classify-by-signature as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);

        let missing = uuid::Uuid::new_v4();
        let resp_404 = app
            .clone()
            .oneshot(json_request(
                Method::POST,
                format!(
                    "/api/v1/projects/{project_id}/reports/runs/{missing}/classify-by-signature"
                ),
                &token,
                Some(body),
            ))
            .await
            .expect("classify-by-signature missing run");
        assert_eq!(resp_404.status(), StatusCode::NOT_FOUND, "{op} 404");
        credit(op, 404);
    }

    // CI configs / dispatches / run-in-ci 4xx docs.
    let ci_cfg = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/ci-configs"),
                &token,
                Some(serde_json::json!({
                    "provider": "github",
                    "name": format!("r2-ci-{suffix}"),
                    "webhook_secret": "r2-secret",
                    "config": {
                        "token": "tok",
                        "owner": "acme",
                        "repo": "demo",
                        "workflow_id": "ci.yml"
                    }
                })),
            ))
            .await
            .expect("create ci config for 4xx"),
    )
    .await;
    let ci_cfg_id = ci_cfg["id"].as_str().expect("ci config id").to_string();
    let ci_other = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/ci-configs"),
                &token,
                Some(serde_json::json!({
                    "provider": "other",
                    "name": format!("r2-other-{suffix}"),
                    "config": {}
                })),
            ))
            .await
            .expect("create other-provider ci config"),
    )
    .await;
    let ci_other_id = ci_other["id"].as_str().expect("other ci id").to_string();
    let ghost_ci = uuid::Uuid::new_v4();

    let dispatch = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/ci-configs/{ci_cfg_id}/dispatch"),
                &token,
                Some(serde_json::json!({ "inputs": {} })),
            ))
            .await
            .expect("dispatch ci for 4xx (may fail upstream)"),
    )
    .await;
    let dispatch_id = dispatch["id"].as_str().expect("dispatch id").to_string();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/ci-configs"),
            "GET /api/v1/projects/{project_id}/ci-configs",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/ci-configs"),
            "POST /api/v1/projects/{project_id}/ci-configs",
            Some(serde_json::json!({
                "provider": "github",
                "name": "denied",
                "config": {
                    "token": "tok",
                    "owner": "acme",
                    "repo": "demo",
                    "workflow_id": "ci.yml"
                }
            })),
        ),
        (
            Method::GET,
            format!("/api/v1/ci-configs/{ci_cfg_id}"),
            "GET /api/v1/ci-configs/{id}",
            None,
        ),
        (
            Method::PUT,
            format!("/api/v1/ci-configs/{ci_cfg_id}"),
            "PUT /api/v1/ci-configs/{id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/ci-configs/{ci_cfg_id}"),
            "DELETE /api/v1/ci-configs/{id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/ci-configs/{ci_cfg_id}/test"),
            "POST /api/v1/ci-configs/{id}/test",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/ci-configs/{ci_cfg_id}/dispatch"),
            "POST /api/v1/ci-configs/{id}/dispatch",
            Some(serde_json::json!({ "inputs": {} })),
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/ci-dispatches"),
            "GET /api/v1/projects/{project_id}/ci-dispatches",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/ci-dispatches/{dispatch_id}"),
            "GET /api/v1/ci-dispatches/{id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/run-in-ci"),
            "POST /api/v1/projects/{project_id}/run-in-ci",
            Some(serde_json::json!({ "repo_id": ghost_ci })),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("ci op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let create_ci_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/ci-configs"),
            &token,
            Some(serde_json::json!({
                "provider": "github",
                "name": "ghost",
                "config": {
                    "token": "tok",
                    "owner": "acme",
                    "repo": "demo",
                    "workflow_id": "ci.yml"
                }
            })),
        ))
        .await
        .expect("create ci config missing project");
    assert_eq!(create_ci_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/ci-configs", 404);

    let put_ci_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/ci-configs/{ghost_ci}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("update missing ci config");
    assert_eq!(put_ci_404.status(), StatusCode::NOT_FOUND);
    credit("PUT /api/v1/ci-configs/{id}", 404);

    let del_ci_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/ci-configs/{ghost_ci}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing ci config");
    assert_eq!(del_ci_404.status(), StatusCode::NOT_FOUND);
    credit("DELETE /api/v1/ci-configs/{id}", 404);

    let test_ci_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/ci-configs/{ghost_ci}/test"),
            &token,
            None,
        ))
        .await
        .expect("test missing ci config");
    assert_eq!(test_ci_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/ci-configs/{id}/test", 404);

    let test_ci_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/ci-configs/{ci_other_id}/test"),
            &token,
            None,
        ))
        .await
        .expect("test unsupported provider");
    assert_eq!(test_ci_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/ci-configs/{id}/test", 400);

    let dispatch_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/ci-configs/{ghost_ci}/dispatch"),
            &token,
            Some(serde_json::json!({ "inputs": {} })),
        ))
        .await
        .expect("dispatch missing ci config");
    assert_eq!(dispatch_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/ci-configs/{id}/dispatch", 404);

    let run_in_ci_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/run-in-ci"),
            &token,
            Some(serde_json::json!({ "repo_id": ghost_ci })),
        ))
        .await
        .expect("run-in-ci missing project");
    assert_eq!(run_in_ci_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/run-in-ci", 404);

    // CI-report tokens + CI run lifecycle 4xx docs.
    let ci_token = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/ci-tokens"),
                &token,
                Some(serde_json::json!({ "name": format!("r2-ci-tok-{suffix}") })),
            ))
            .await
            .expect("create ci token for 4xx"),
    )
    .await;
    let ci_token_id = ci_token["token"]["id"]
        .as_str()
        .or_else(|| ci_token["id"].as_str())
        .expect("ci token id")
        .to_string();
    let ghost_ci_token = uuid::Uuid::new_v4();
    let ghost_ci_run = uuid::Uuid::new_v4();

    let ci_run = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/ci/runs"),
                &token,
                Some(serde_json::json!({
                    "name": format!("R2 CI Run {suffix}"),
                    "external_ref": format!("r2-ci-{suffix}")
                })),
            ))
            .await
            .expect("open ci run for 4xx"),
    )
    .await;
    let ci_run_id = ci_run["run"]["id"]
        .as_str()
        .or_else(|| ci_run["id"].as_str())
        .expect("ci run id")
        .to_string();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/ci-tokens"),
            "GET /api/v1/projects/{project_id}/ci-tokens",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/ci-tokens"),
            "POST /api/v1/projects/{project_id}/ci-tokens",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/ci-tokens/{ci_token_id}"),
            "DELETE /api/v1/projects/{project_id}/ci-tokens/{token_id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/ci/runs"),
            "POST /api/v1/projects/{project_id}/ci/runs",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/ci/runs/{ci_run_id}"),
            "GET /api/v1/projects/{project_id}/ci/runs/{run_id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/ci/runs/{ci_run_id}/start"),
            "POST /api/v1/projects/{project_id}/ci/runs/{run_id}/start",
            Some(serde_json::json!({})),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/ci/runs/{ci_run_id}/results"),
            "POST /api/v1/projects/{project_id}/ci/runs/{run_id}/results",
            Some(serde_json::json!({
                "results": [{ "status": "passed", "case_key": "NOPE" }]
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/ci/runs/{ci_run_id}/ingest"),
            "POST /api/v1/projects/{project_id}/ci/runs/{run_id}/ingest",
            Some(serde_json::json!({
                "format": "junit",
                "content": "<?xml version=\"1.0\"?><testsuite name=\"x\" tests=\"0\"/>"
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/ci/runs/{ci_run_id}/close"),
            "POST /api/v1/projects/{project_id}/ci/runs/{run_id}/close",
            Some(serde_json::json!({})),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("ci-report op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let create_tok_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/ci-tokens"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("create ci token missing project");
    assert_eq!(create_tok_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/ci-tokens", 404);

    let revoke_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/ci-tokens/{ghost_ci_token}"),
            &token,
            None,
        ))
        .await
        .expect("revoke missing ci token");
    assert_eq!(revoke_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/ci-tokens/{token_id}",
        404,
    );

    let open_run_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/ci/runs"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("open ci run missing project");
    assert_eq!(open_run_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/ci/runs", 404);

    for (method, path, op, body) in [
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/ci/runs/{ghost_ci_run}/start"),
            "POST /api/v1/projects/{project_id}/ci/runs/{run_id}/start",
            Some(serde_json::json!({})),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/ci/runs/{ghost_ci_run}/results"),
            "POST /api/v1/projects/{project_id}/ci/runs/{run_id}/results",
            Some(serde_json::json!({
                "results": [{ "status": "passed" }]
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/ci/runs/{ghost_ci_run}/ingest"),
            "POST /api/v1/projects/{project_id}/ci/runs/{run_id}/ingest",
            Some(serde_json::json!({
                "format": "junit",
                "content": "<testsuite/>"
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/ci/runs/{ghost_ci_run}/close"),
            "POST /api/v1/projects/{project_id}/ci/runs/{run_id}/close",
            Some(serde_json::json!({})),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &token, body))
            .await
            .expect("ci-report missing run");
        assert_eq!(resp.status(), StatusCode::NOT_FOUND, "{op}");
        credit(op, 404);
    }

    let close_ok = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/ci/runs/{ci_run_id}/close"),
            &token,
            Some(serde_json::json!({})),
        ))
        .await
        .expect("close ci run for 409 credits");
    assert_eq!(close_ok.status(), StatusCode::OK);

    for (path, op, body) in [
        (
            format!("/api/v1/projects/{project_id}/ci/runs/{ci_run_id}/start"),
            "POST /api/v1/projects/{project_id}/ci/runs/{run_id}/start",
            Some(serde_json::json!({})),
        ),
        (
            format!("/api/v1/projects/{project_id}/ci/runs/{ci_run_id}/results"),
            "POST /api/v1/projects/{project_id}/ci/runs/{run_id}/results",
            Some(serde_json::json!({
                "results": [{ "status": "passed" }]
            })),
        ),
        (
            format!("/api/v1/projects/{project_id}/ci/runs/{ci_run_id}/ingest"),
            "POST /api/v1/projects/{project_id}/ci/runs/{run_id}/ingest",
            Some(serde_json::json!({
                "format": "junit",
                "content": "<testsuite/>"
            })),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(Method::POST, path, &token, body))
            .await
            .expect("ci-report closed run");
        assert_eq!(resp.status(), StatusCode::CONFLICT, "{op}");
        credit(op, 409);
    }

    // Users + imports + ingest 4xx docs.
    let other_user = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/users",
                &token,
                Some(serde_json::json!({
                    "email": format!("r2-user-{suffix}@example.com"),
                    "display_name": "R2 User",
                    "password": format!("R2-User-{suffix}-Aa1!"),
                    "is_system_admin": false
                })),
            ))
            .await
            .expect("create user for 4xx"),
    )
    .await;
    let other_user_id = other_user["id"].as_str().expect("user id").to_string();
    let ghost_user_id = uuid::Uuid::new_v4();

    let self_admin = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/users",
                &token,
                Some(serde_json::json!({
                    "email": format!("r2-selfadmin-{suffix}@example.com"),
                    "display_name": "R2 SelfAdmin",
                    "password": format!("R2-Self-{suffix}-Aa1!"),
                    "is_system_admin": true
                })),
            ))
            .await
            .expect("create self-admin for delete 400"),
    )
    .await;
    let self_admin_id = self_admin["id"]
        .as_str()
        .expect("self admin id")
        .to_string();
    let self_admin_email = self_admin["email"]
        .as_str()
        .expect("self admin email")
        .to_string();
    let self_admin_token = vulyk_api::auth::issue_jwt(
        uuid::Uuid::parse_str(&self_admin_id).expect("uuid"),
        &self_admin_email,
        true,
        "api-coverage-test-jwt-secret",
        1,
    )
    .expect("issue self-admin JWT");

    for (method, path, op, body) in [
        (
            Method::GET,
            "/api/v1/users".to_string(),
            "GET /api/v1/users",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/users/{other_user_id}"),
            "GET /api/v1/users/{id}",
            None,
        ),
        (
            Method::PUT,
            format!("/api/v1/users/{other_user_id}"),
            "PUT /api/v1/users/{id}",
            Some(serde_json::json!({ "display_name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/users/{other_user_id}"),
            "DELETE /api/v1/users/{id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/imports:preview"),
            "POST /api/v1/projects/{project_id}/imports:preview",
            Some(serde_json::json!({
                "importer_id": "csv",
                "format": "csv",
                "content": "key,title\nA,B\n",
                "field_mapping": {}
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/imports"),
            "POST /api/v1/projects/{project_id}/imports",
            Some(serde_json::json!({
                "importer_id": "csv",
                "format": "csv",
                "content": "key,title\nA,B\n",
                "field_mapping": {},
                "dry_run": true
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/ingest"),
            "POST /api/v1/projects/{project_id}/ingest",
            Some(serde_json::json!({
                "format": "junit",
                "content": "<?xml version=\"1.0\"?><testsuite name=\"x\" tests=\"0\"/>"
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/runs/{run_items_id}/ingest"),
            "POST /api/v1/runs/{id}/ingest",
            Some(serde_json::json!({
                "format": "junit",
                "content": "<?xml version=\"1.0\"?><testsuite name=\"x\" tests=\"0\"/>"
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/runs/{run_items_id}/results:bulk"),
            "POST /api/v1/runs/{id}/results:bulk",
            Some(serde_json::json!({
                "results": [{ "status": "passed" }]
            })),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("users/imports/ingest op as non-admin");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let get_user_404 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/users/{ghost_user_id}"),
            &token,
            None,
        ))
        .await
        .expect("get missing user");
    assert_eq!(get_user_404.status(), StatusCode::NOT_FOUND);
    credit("GET /api/v1/users/{id}", 404);

    let put_user_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/users/{ghost_user_id}"),
            &token,
            Some(serde_json::json!({ "display_name": "ghost" })),
        ))
        .await
        .expect("update missing user");
    assert_eq!(put_user_404.status(), StatusCode::NOT_FOUND);
    credit("PUT /api/v1/users/{id}", 404);

    let del_user_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/users/{ghost_user_id}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing user");
    assert_eq!(del_user_404.status(), StatusCode::NOT_FOUND);
    credit("DELETE /api/v1/users/{id}", 404);

    let del_self_400 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/users/{self_admin_id}"),
            &self_admin_token,
            None,
        ))
        .await
        .expect("delete own user");
    assert_eq!(del_self_400.status(), StatusCode::BAD_REQUEST);
    credit("DELETE /api/v1/users/{id}", 400);

    let import_preview_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/imports:preview"),
            &token,
            Some(serde_json::json!({
                "importer_id": "csv",
                "format": "csv",
                "content": "key,title\nA,B\n",
                "field_mapping": {}
            })),
        ))
        .await
        .expect("import preview missing project");
    assert_eq!(import_preview_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/imports:preview", 404);

    let import_run_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/imports"),
            &token,
            Some(serde_json::json!({
                "importer_id": "csv",
                "format": "csv",
                "content": "key,title\nA,B\n",
                "field_mapping": {},
                "dry_run": true
            })),
        ))
        .await
        .expect("import run missing project");
    assert_eq!(import_run_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/imports", 404);

    let pipe_ingest_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/ingest"),
            &token,
            Some(serde_json::json!({
                "format": "junit",
                "content": "<testsuite/>"
            })),
        ))
        .await
        .expect("pipeline ingest missing project");
    assert_eq!(pipe_ingest_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/ingest", 404);

    let ghost_run_ingest = uuid::Uuid::new_v4();
    let run_ingest_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/runs/{ghost_run_ingest}/ingest"),
            &token,
            Some(serde_json::json!({
                "format": "junit",
                "content": "<testsuite/>"
            })),
        ))
        .await
        .expect("run ingest missing run");
    assert_eq!(run_ingest_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/runs/{id}/ingest", 404);

    let bulk_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/runs/{ghost_run_ingest}/results:bulk"),
            &token,
            Some(serde_json::json!({
                "results": [{ "status": "passed" }]
            })),
        ))
        .await
        .expect("bulk results missing run");
    assert_eq!(bulk_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/runs/{id}/results:bulk", 404);

    // Preferences / tokens / shared-steps GET / admin config 4xx docs.
    let shared = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/shared-steps"),
                &token,
                Some(serde_json::json!({
                    "name": format!("R2 Shared {suffix}"),
                    "lines": [{ "action": "do", "expected_result": "ok", "data": "" }]
                })),
            ))
            .await
            .expect("create shared step for 4xx"),
    )
    .await;
    let shared_id = shared["id"].as_str().expect("shared step id").to_string();
    let ghost_tok = uuid::Uuid::new_v4();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/preferences/case-list-columns"),
            "GET /api/v1/projects/{project_id}/preferences/case-list-columns",
            None,
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/preferences/case-list-columns"),
            "PUT /api/v1/projects/{project_id}/preferences/case-list-columns",
            Some(serde_json::json!({ "columns": [] })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/preferences/case-list-columns"),
            "DELETE /api/v1/projects/{project_id}/preferences/case-list-columns",
            None,
        ),
        (
            Method::GET,
            "/api/v1/tokens".to_string(),
            "GET /api/v1/tokens",
            None,
        ),
        (
            Method::POST,
            "/api/v1/tokens".to_string(),
            "POST /api/v1/tokens",
            Some(serde_json::json!({
                "name": "denied",
                "project_id": project_id,
                "permissions": ["view_project"]
            })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/tokens/{ghost_tok}"),
            "DELETE /api/v1/tokens/{id}",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/shared-steps"),
            "GET /api/v1/projects/{project_id}/shared-steps",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/shared-steps/{shared_id}"),
            "GET /api/v1/projects/{project_id}/shared-steps/{shared_step_id}",
            None,
        ),
        (
            Method::POST,
            "/api/v1/admin/config/export".to_string(),
            "POST /api/v1/admin/config/export",
            Some(serde_json::json!({ "format": "json" })),
        ),
        (
            Method::POST,
            "/api/v1/admin/config/import/preview".to_string(),
            "POST /api/v1/admin/config/import/preview",
            Some(serde_json::json!({
                "format": "json",
                "content": "{}"
            })),
        ),
        (
            Method::POST,
            "/api/v1/admin/config/import".to_string(),
            "POST /api/v1/admin/config/import",
            Some(serde_json::json!({
                "format": "json",
                "content": "{}",
                "dry_run": true
            })),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("prefs/tokens/shared/config op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let put_pref_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{missing_project}/preferences/case-list-columns"),
            &token,
            Some(serde_json::json!({ "columns": [] })),
        ))
        .await
        .expect("put preferences missing project");
    assert_eq!(put_pref_404.status(), StatusCode::NOT_FOUND);
    credit(
        "PUT /api/v1/projects/{project_id}/preferences/case-list-columns",
        404,
    );

    let del_pref_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{missing_project}/preferences/case-list-columns"),
            &token,
            None,
        ))
        .await
        .expect("delete preferences missing project");
    assert_eq!(del_pref_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/preferences/case-list-columns",
        404,
    );

    let create_tok_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/tokens",
            &token,
            Some(serde_json::json!({
                "name": "ghost",
                "project_id": missing_project,
                "permissions": ["view_project"]
            })),
        ))
        .await
        .expect("create token missing project");
    assert_eq!(create_tok_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/tokens", 404);

    let revoke_tok_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/tokens/{ghost_tok}"),
            &token,
            None,
        ))
        .await
        .expect("revoke missing token");
    assert_eq!(revoke_tok_404.status(), StatusCode::NOT_FOUND);
    credit("DELETE /api/v1/tokens/{id}", 404);

    // Auth MFA setup/confirm edge 4xx docs.
    let sso_email = format!("r2-sso-{suffix}@example.com");
    let sso_user_id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, 'R2 SSO', NULL, FALSE) RETURNING id"#,
    )
    .bind(&sso_email)
    .fetch_one(&pool)
    .await
    .expect("insert SSO user without password");
    let sso_token = vulyk_api::auth::issue_jwt(
        sso_user_id,
        &sso_email,
        false,
        "api-coverage-test-jwt-secret",
        1,
    )
    .expect("issue SSO JWT");
    let setup_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/auth/mfa/totp/setup",
            &sso_token,
            None,
        ))
        .await
        .expect("totp setup for SSO user");
    assert_eq!(setup_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/auth/mfa/totp/setup", 400);

    // Password account with MFA already enabled → setup/confirm 409.
    let mfa_email = format!("r2-mfa-{suffix}@example.com");
    let mfa_password = format!("R2-Mfa-{suffix}-Aa1!");
    let mfa_user_id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin, mfa_totp_enabled)
           VALUES ($1, 'R2 MFA', $2, FALSE, TRUE) RETURNING id"#,
    )
    .bind(&mfa_email)
    .bind(vulyk_api::auth::hash_password(&mfa_password).expect("hash"))
    .fetch_one(&pool)
    .await
    .expect("insert MFA-enabled user");
    let mfa_token = vulyk_api::auth::issue_jwt(
        mfa_user_id,
        &mfa_email,
        false,
        "api-coverage-test-jwt-secret",
        1,
    )
    .expect("issue MFA JWT");
    let setup_409 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/auth/mfa/totp/setup",
            &mfa_token,
            None,
        ))
        .await
        .expect("totp setup when already enabled");
    assert_eq!(setup_409.status(), StatusCode::CONFLICT);
    credit("POST /api/v1/auth/mfa/totp/setup", 409);

    let confirm_409 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/auth/mfa/totp/confirm",
            &mfa_token,
            Some(serde_json::json!({ "code": "000000" })),
        ))
        .await
        .expect("totp confirm when already enabled");
    assert_eq!(confirm_409.status(), StatusCode::CONFLICT);
    credit("POST /api/v1/auth/mfa/totp/confirm", 409);

    // Documents + jobs + requirement custom-fields leftover 4xx docs.
    let doc = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/documents"),
                &token,
                Some(serde_json::json!({
                    "name": format!("r2-doc-{suffix}.md"),
                    "content_type": "text/markdown",
                    "content": "# hello"
                })),
            ))
            .await
            .expect("create document for 4xx"),
    )
    .await;
    let doc_id = doc["id"].as_str().expect("document id").to_string();
    let ghost_doc = uuid::Uuid::new_v4();

    let req_cf = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                format!("/api/v1/projects/{project_id}/requirements"),
                &token,
                Some(serde_json::json!({
                    "key": format!("R2-REQ-{suffix}"),
                    "title": format!("R2 Req {suffix}")
                })),
            ))
            .await
            .expect("create requirement for CF 4xx"),
    )
    .await;
    let req_cf_id = req_cf["id"].as_str().expect("requirement id").to_string();
    let ghost_req = uuid::Uuid::new_v4();
    let ghost_req_field = uuid::Uuid::new_v4();

    let job_id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO jobs (kind, payload, max_attempts)
           VALUES ('ingest', $1::jsonb, 1)
           RETURNING id"#,
    )
    .bind(serde_json::json!({ "project_id": project_id }))
    .fetch_one(&pool)
    .await
    .expect("insert scoped job for 403");

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/documents"),
            "GET /api/v1/projects/{project_id}/documents",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/documents"),
            "POST /api/v1/projects/{project_id}/documents",
            Some(serde_json::json!({
                "name": "denied.md",
                "content_type": "text/markdown",
                "content": "x"
            })),
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/documents/{doc_id}"),
            "GET /api/v1/projects/{project_id}/documents/{document_id}",
            None,
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/documents/{doc_id}"),
            "DELETE /api/v1/projects/{project_id}/documents/{document_id}",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/jobs/{job_id}"),
            "GET /api/v1/jobs/{id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/requirements/{req_cf_id}/custom-fields"),
            "POST /api/v1/projects/{project_id}/requirements/{id}/custom-fields",
            Some(serde_json::json!([{
                "field_id": ghost_req_field,
                "value": "x"
            }])),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("documents/jobs/req-cf op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let create_doc_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{missing_project}/documents"),
            &token,
            Some(serde_json::json!({
                "name": "ghost.md",
                "content_type": "text/markdown",
                "content": "x"
            })),
        ))
        .await
        .expect("create document missing project");
    assert_eq!(create_doc_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/documents", 404);

    let del_doc_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/documents/{ghost_doc}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing document");
    assert_eq!(del_doc_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/documents/{document_id}",
        404,
    );

    let req_cf_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/requirements/{ghost_req}/custom-fields"),
            &token,
            Some(serde_json::json!([{
                "field_id": ghost_req_field,
                "value": "x"
            }])),
        ))
        .await
        .expect("set requirement CF missing requirement");
    assert_eq!(req_cf_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/requirements/{id}/custom-fields",
        404,
    );

    let req_cf_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/requirements/{req_cf_id}/custom-fields"),
            &token,
            Some(serde_json::json!([{
                "field_id": ghost_req_field,
                "value": "x"
            }])),
        ))
        .await
        .expect("set requirement CF unknown field");
    assert_eq!(req_cf_400.status(), StatusCode::BAD_REQUEST);
    credit(
        "POST /api/v1/projects/{project_id}/requirements/{id}/custom-fields",
        400,
    );

    // Global automation-repos 4xx docs.
    let auto_repo = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/automation-repos",
                &token,
                Some(serde_json::json!({
                    "name": format!("R2 Auto {suffix}"),
                    "provider": "github",
                    "remote_url": "https://github.com/acme/r2-demo.git",
                    "branch": "main",
                    "project_ids": [project_id]
                })),
            ))
            .await
            .expect("create automation repo for 4xx"),
    )
    .await;
    let auto_repo_id = auto_repo["id"].as_str().expect("repo id").to_string();
    let generic_repo = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/automation-repos",
                &token,
                Some(serde_json::json!({
                    "name": format!("R2 Generic {suffix}"),
                    "provider": "generic",
                    "remote_url": "https://git.example.com/acme/r2.git",
                    "branch": "main",
                    "project_ids": [project_id]
                })),
            ))
            .await
            .expect("create generic automation repo"),
    )
    .await;
    let generic_repo_id = generic_repo["id"]
        .as_str()
        .expect("generic repo id")
        .to_string();
    let ghost_auto = uuid::Uuid::new_v4();

    for (method, path, op, body) in [
        (
            Method::POST,
            "/api/v1/automation-repos".to_string(),
            "POST /api/v1/automation-repos",
            Some(serde_json::json!({
                "name": "denied",
                "provider": "github",
                "remote_url": "https://github.com/acme/denied.git",
                "branch": "main",
                "project_ids": [project_id]
            })),
        ),
        (
            Method::GET,
            format!("/api/v1/automation-repos/{auto_repo_id}"),
            "GET /api/v1/automation-repos/{id}",
            None,
        ),
        (
            Method::PATCH,
            format!("/api/v1/automation-repos/{auto_repo_id}"),
            "PATCH /api/v1/automation-repos/{id}",
            Some(serde_json::json!({ "name": "denied" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/automation-repos/{auto_repo_id}"),
            "DELETE /api/v1/automation-repos/{id}",
            None,
        ),
        (
            Method::PUT,
            format!("/api/v1/automation-repos/{auto_repo_id}/projects"),
            "PUT /api/v1/automation-repos/{id}/projects",
            Some(serde_json::json!({ "project_ids": [project_id] })),
        ),
        (
            Method::POST,
            "/api/v1/automation-repos/test".to_string(),
            "POST /api/v1/automation-repos/test",
            Some(serde_json::json!({
                "provider": "github",
                "remote_url": "https://github.com/acme/x.git",
                "branch": "main",
                "project_ids": [project_id]
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/automation-repos/{auto_repo_id}/test"),
            "POST /api/v1/automation-repos/{id}/test",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/automation-repos/{auto_repo_id}/reindex"),
            "POST /api/v1/automation-repos/{id}/reindex",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/automation-repos/{auto_repo_id}/branches"),
            "GET /api/v1/automation-repos/{id}/branches",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/automation-repos/{auto_repo_id}/pulls"),
            "GET /api/v1/automation-repos/{id}/pulls",
            None,
        ),
        (
            Method::POST,
            "/api/v1/automation-repos/branches".to_string(),
            "POST /api/v1/automation-repos/branches",
            Some(serde_json::json!({
                "provider": "github",
                "remote_url": "https://github.com/acme/x.git",
                "project_ids": [project_id]
            })),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("automation-repo op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let create_auto_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/automation-repos",
            &token,
            Some(serde_json::json!({
                "name": "ghost",
                "provider": "github",
                "remote_url": "https://github.com/acme/ghost.git",
                "branch": "main",
                "project_ids": [missing_project]
            })),
        ))
        .await
        .expect("create automation repo missing project");
    assert_eq!(create_auto_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/automation-repos", 404);

    let patch_auto_404 = app
        .clone()
        .oneshot(json_request(
            Method::PATCH,
            format!("/api/v1/automation-repos/{ghost_auto}"),
            &token,
            Some(serde_json::json!({ "name": "ghost" })),
        ))
        .await
        .expect("patch missing automation repo");
    assert_eq!(patch_auto_404.status(), StatusCode::NOT_FOUND);
    credit("PATCH /api/v1/automation-repos/{id}", 404);

    let del_auto_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/automation-repos/{ghost_auto}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing automation repo");
    assert_eq!(del_auto_404.status(), StatusCode::NOT_FOUND);
    credit("DELETE /api/v1/automation-repos/{id}", 404);

    let set_proj_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/automation-repos/{ghost_auto}/projects"),
            &token,
            Some(serde_json::json!({ "project_ids": [project_id] })),
        ))
        .await
        .expect("set projects missing repo");
    assert_eq!(set_proj_404.status(), StatusCode::NOT_FOUND);
    credit("PUT /api/v1/automation-repos/{id}/projects", 404);

    let test_prev_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/automation-repos/test",
            &token,
            Some(serde_json::json!({
                "provider": "github",
                "remote_url": "https://github.com/acme/x.git",
                "branch": "main",
                "project_ids": [missing_project]
            })),
        ))
        .await
        .expect("test preview missing project");
    assert_eq!(test_prev_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/automation-repos/test", 404);

    let test_id_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/automation-repos/{ghost_auto}/test"),
            &token,
            None,
        ))
        .await
        .expect("test missing repo");
    assert_eq!(test_id_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/automation-repos/{id}/test", 404);

    let reindex_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/automation-repos/{ghost_auto}/reindex"),
            &token,
            None,
        ))
        .await
        .expect("reindex missing repo");
    assert_eq!(reindex_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/automation-repos/{id}/reindex", 404);

    let branches_400 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/automation-repos/{generic_repo_id}/branches"),
            &token,
            None,
        ))
        .await
        .expect("branches on generic provider");
    assert_eq!(branches_400.status(), StatusCode::BAD_REQUEST);
    credit("GET /api/v1/automation-repos/{id}/branches", 400);

    let pulls_400 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/automation-repos/{generic_repo_id}/pulls"),
            &token,
            None,
        ))
        .await
        .expect("pulls on generic provider");
    assert_eq!(pulls_400.status(), StatusCode::BAD_REQUEST);
    credit("GET /api/v1/automation-repos/{id}/pulls", 400);

    let get_auto_404 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/automation-repos/{ghost_auto}"),
            &token,
            None,
        ))
        .await
        .expect("get missing automation repo");
    assert_eq!(get_auto_404.status(), StatusCode::NOT_FOUND);
    credit("GET /api/v1/automation-repos/{id}", 404);

    let branches_404 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/automation-repos/{ghost_auto}/branches"),
            &token,
            None,
        ))
        .await
        .expect("branches missing repo");
    assert_eq!(branches_404.status(), StatusCode::NOT_FOUND);
    credit("GET /api/v1/automation-repos/{id}/branches", 404);

    let pulls_404 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/automation-repos/{ghost_auto}/pulls"),
            &token,
            None,
        ))
        .await
        .expect("pulls missing repo");
    assert_eq!(pulls_404.status(), StatusCode::NOT_FOUND);
    credit("GET /api/v1/automation-repos/{id}/pulls", 404);

    let create_auto_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/automation-repos",
            &token,
            Some(serde_json::json!({
                "name": "bad",
                "provider": "jenkins",
                "remote_url": "https://github.com/acme/x.git",
                "branch": "main",
                "project_ids": [project_id]
            })),
        ))
        .await
        .expect("create with bad provider");
    assert_eq!(create_auto_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/automation-repos", 400);

    let patch_auto_400 = app
        .clone()
        .oneshot(json_request(
            Method::PATCH,
            format!("/api/v1/automation-repos/{auto_repo_id}"),
            &token,
            Some(serde_json::json!({ "provider": "jenkins" })),
        ))
        .await
        .expect("patch with bad provider");
    assert_eq!(patch_auto_400.status(), StatusCode::BAD_REQUEST);
    credit("PATCH /api/v1/automation-repos/{id}", 400);

    let test_prev_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/automation-repos/test",
            &token,
            Some(serde_json::json!({
                "provider": "jenkins",
                "remote_url": "https://github.com/acme/x.git",
                "branch": "main",
                "project_ids": [project_id]
            })),
        ))
        .await
        .expect("test preview bad provider");
    assert_eq!(test_prev_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/automation-repos/test", 400);

    let branches_prev_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/automation-repos/branches",
            &token,
            Some(serde_json::json!({
                "provider": "generic",
                "remote_url": "https://git.example.com/acme/x.git",
                "project_ids": [project_id]
            })),
        ))
        .await
        .expect("branches preview generic provider");
    assert_eq!(branches_prev_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/automation-repos/branches", 400);

    // Project-scoped automation-repos / legacy automation-repo 4xx docs.
    let empty_proj = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/projects",
                &token,
                Some(serde_json::json!({
                    "name": format!("R2 Auto Empty {suffix}"),
                    "key": format!("AE{}", &suffix.to_string()[..6].to_uppercase())
                })),
            ))
            .await
            .expect("create empty auto project"),
    )
    .await;
    let empty_project_id = empty_proj["id"]
        .as_str()
        .expect("empty project id")
        .to_string();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/automation-repos"),
            "GET /api/v1/projects/{project_id}/automation-repos",
            None,
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/automation-repos/default"),
            "PUT /api/v1/projects/{project_id}/automation-repos/default",
            Some(serde_json::json!({ "repo_id": ghost_auto })),
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/automation-repo"),
            "GET /api/v1/projects/{project_id}/automation-repo",
            None,
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/automation-repo"),
            "PUT /api/v1/projects/{project_id}/automation-repo",
            Some(serde_json::json!({
                "provider": "github",
                "remote_url": "https://github.com/acme/denied.git",
                "branch": "main"
            })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/automation-repo"),
            "DELETE /api/v1/projects/{project_id}/automation-repo",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/automation-repo/test"),
            "POST /api/v1/projects/{project_id}/automation-repo/test",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/automation-repo/reindex"),
            "POST /api/v1/projects/{project_id}/automation-repo/reindex",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("project automation-repo op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{missing_project}/automation-repos"),
            "GET /api/v1/projects/{project_id}/automation-repos",
            None,
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{missing_project}/automation-repos/default"),
            "PUT /api/v1/projects/{project_id}/automation-repos/default",
            Some(serde_json::json!({ "repo_id": ghost_auto })),
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{missing_project}/automation-repo"),
            "GET /api/v1/projects/{project_id}/automation-repo",
            None,
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{missing_project}/automation-repo"),
            "PUT /api/v1/projects/{project_id}/automation-repo",
            Some(serde_json::json!({
                "provider": "github",
                "remote_url": "https://github.com/acme/x.git",
                "branch": "main"
            })),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &token, body))
            .await
            .expect("project automation-repo missing project");
        assert_eq!(resp.status(), StatusCode::NOT_FOUND, "{op}");
        credit(op, 404);
    }

    let reindex_empty_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{empty_project_id}/automation-repo/reindex"),
            &token,
            None,
        ))
        .await
        .expect("reindex with no repo");
    assert_eq!(reindex_empty_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/automation-repo/reindex",
        404,
    );

    let test_empty_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{empty_project_id}/automation-repo/test"),
            &token,
            None,
        ))
        .await
        .expect("test with no repo");
    assert_eq!(test_empty_400.status(), StatusCode::BAD_REQUEST);
    credit(
        "POST /api/v1/projects/{project_id}/automation-repo/test",
        400,
    );

    let default_400 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/automation-repos/default"),
            &token,
            Some(serde_json::json!({ "repo_id": ghost_auto })),
        ))
        .await
        .expect("set default unlinked repo");
    assert_eq!(default_400.status(), StatusCode::BAD_REQUEST);
    credit(
        "PUT /api/v1/projects/{project_id}/automation-repos/default",
        400,
    );

    let upsert_400 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/automation-repo"),
            &token,
            Some(serde_json::json!({
                "provider": "jenkins",
                "remote_url": "https://github.com/acme/x.git",
                "branch": "main"
            })),
        ))
        .await
        .expect("upsert bad provider");
    assert_eq!(upsert_400.status(), StatusCode::BAD_REQUEST);
    credit("PUT /api/v1/projects/{project_id}/automation-repo", 400);
}

#[tokio::test]
async fn authenticated_resource_crud_credits_round_three() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping resource CRUD credit sweep round three: DATABASE_URL not set");
        return;
    };
    std::env::set_var("VULYK_EGRESS_ALLOW_PRIVATE", "1");
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect API coverage database");
    vulyk_api::db::migrate(&pool)
        .await
        .expect("migrate API coverage database");
    let token = insert_admin_token(&pool).await;
    let app = app_router(test_state(pool.clone(), true));
    let credit = |op: &str, status: u16| {
        credit_status(op, status, "api_coverage::authenticated_resource_crud_r3");
    };

    let suffix = uuid::Uuid::new_v4().simple();
    let project_key = format!("R3{}", suffix.to_string()[..6].to_uppercase());
    let project = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/projects",
                &token,
                Some(serde_json::json!({
                    "name": format!("CRUD R3 {suffix}"),
                    "key": project_key
                })),
            ))
            .await
            .expect("create project"),
    )
    .await;
    let project_id = project["id"].as_str().expect("project id").to_string();
    let p = |suffix: &str| format!("/api/v1/projects/{project_id}{suffix}");

    // --- CI configs GET/PUT/DELETE ---
    let ci = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/ci-configs"),
                &token,
                Some(serde_json::json!({
                    "provider": "github",
                    "name": "r3-github",
                    "webhook_secret": "r3-secret",
                    "config": {
                        "token": "tok",
                        "owner": "acme",
                        "repo": "demo",
                        "workflow_id": "ci.yml"
                    }
                })),
            ))
            .await
            .expect("create ci config"),
    )
    .await;
    let ci_id = ci["id"].as_str().expect("ci id").to_string();
    let ci_get = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/ci-configs/{ci_id}"),
            &token,
            None,
        ))
        .await
        .expect("get ci config");
    assert_eq!(ci_get.status(), StatusCode::OK);
    credit("GET /api/v1/ci-configs/{id}", 200);
    let ci_put = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/ci-configs/{ci_id}"),
            &token,
            Some(serde_json::json!({ "name": "r3-github-renamed" })),
        ))
        .await
        .expect("put ci config");
    assert_eq!(ci_put.status(), StatusCode::OK);
    credit("PUT /api/v1/ci-configs/{id}", 200);
    let ci_del = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/ci-configs/{ci_id}"),
            &token,
            None,
        ))
        .await
        .expect("delete ci config");
    assert_eq!(ci_del.status(), StatusCode::NO_CONTENT);
    credit("DELETE /api/v1/ci-configs/{id}", 204);

    // --- Integrations CRUD + search/import ---
    let integration = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/integrations"),
                &token,
                Some(serde_json::json!({
                    "kind": "openproject",
                    "name": "R3 OP",
                    "base_url": "https://openproject.example.test",
                    "config": {
                        "project_id": "1",
                        "fixture_requirements": [{
                            "external_id": "99",
                            "external_key": "WP-99",
                            "title": "Coverage requirement",
                            "description": "",
                            "url": "https://openproject.example.test/work_packages/99",
                            "raw": {}
                        }]
                    },
                    "secrets": { "api_token": "fixture-not-real" }
                })),
            ))
            .await
            .expect("create integration"),
    )
    .await;
    credit("POST /api/v1/projects/{project_id}/integrations", 200);
    let integration_id = integration["id"]
        .as_str()
        .expect("integration id")
        .to_string();
    let integ_get = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!("/integrations/{integration_id}")),
            &token,
            None,
        ))
        .await
        .expect("get integration");
    assert_eq!(integ_get.status(), StatusCode::OK);
    credit("GET /api/v1/projects/{project_id}/integrations/{id}", 200);
    let integ_put = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            p(&format!("/integrations/{integration_id}")),
            &token,
            Some(serde_json::json!({ "name": "R3 OP renamed" })),
        ))
        .await
        .expect("put integration");
    assert_eq!(integ_put.status(), StatusCode::OK);
    credit("PUT /api/v1/projects/{project_id}/integrations/{id}", 200);
    let search = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            p(&format!(
                "/integrations/{integration_id}/requirements:search?q=Coverage"
            )),
            &token,
            None,
        ))
        .await
        .expect("search remote requirements");
    assert_eq!(search.status(), StatusCode::OK);
    credit(
        "GET /api/v1/projects/{project_id}/integrations/{id}/requirements:search",
        200,
    );
    let imported = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            p(&format!(
                "/integrations/{integration_id}/requirements:import"
            )),
            &token,
            None,
        ))
        .await
        .expect("import remote requirements");
    assert_eq!(imported.status(), StatusCode::OK);
    credit(
        "POST /api/v1/projects/{project_id}/integrations/{id}/requirements:import",
        200,
    );
    let imported_json = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p(&format!(
                    "/integrations/{integration_id}/requirements:import"
                )),
                &token,
                None,
            ))
            .await
            .expect("import again for id"),
    )
    .await;
    let requirement_id = imported_json[0]["id"]
        .as_str()
        .expect("requirement id")
        .to_string();

    // Requirement custom fields.
    let req_field = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/custom-fields"),
                &token,
                Some(serde_json::json!({
                    "name": "Req Severity",
                    "field_type": "text",
                    "key": format!("req_sev_{suffix}"),
                    "entity": "requirement"
                })),
            ))
            .await
            .expect("create requirement custom field"),
    )
    .await;
    let req_field_id = req_field["id"].as_str().expect("req field id").to_string();
    let req_cf = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            p(&format!("/requirements/{requirement_id}/custom-fields")),
            &token,
            Some(serde_json::json!([{
                "field_id": req_field_id,
                "value": "high"
            }])),
        ))
        .await
        .expect("set requirement custom fields");
    assert_eq!(req_cf.status(), StatusCode::OK);
    credit(
        "POST /api/v1/projects/{project_id}/requirements/{id}/custom-fields",
        200,
    );

    let integ_del = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            p(&format!("/integrations/{integration_id}")),
            &token,
            None,
        ))
        .await
        .expect("delete integration");
    assert_eq!(integ_del.status(), StatusCode::NO_CONTENT);
    credit(
        "DELETE /api/v1/projects/{project_id}/integrations/{id}",
        204,
    );

    // --- Suites-runs POST (rerun) + DELETE ---
    let ingest = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/ingest"),
                &token,
                Some(serde_json::json!({
                    "format": "junit",
                    "content": "<?xml version=\"1.0\"?><testsuite name=\"r3\" tests=\"1\"><testcase classname=\"t\" name=\"ok\" time=\"0.01\"/></testsuite>",
                    "campaign": "R3 Campaign",
                    "iteration": "R3 Iteration",
                    "run_name": "R3 Suite",
                    "created_by_name": "coverage"
                })),
            ))
            .await
            .expect("pipeline ingest"),
    )
    .await;
    let suite_run_id = ingest["run_id"].as_str().expect("suite run id").to_string();
    let suite_rerun = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            p(&format!("/suites-runs/{suite_run_id}")),
            &token,
            None,
        ))
        .await
        .expect("rerun suite");
    assert_eq!(suite_rerun.status(), StatusCode::OK);
    credit(
        "POST /api/v1/projects/{project_id}/suites-runs/{run_id}",
        200,
    );
    let suite_del = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            p(&format!("/suites-runs/{suite_run_id}")),
            &token,
            None,
        ))
        .await
        .expect("delete suite run");
    assert_eq!(suite_del.status(), StatusCode::NO_CONTENT);
    credit(
        "DELETE /api/v1/projects/{project_id}/suites-runs/{run_id}",
        204,
    );

    // --- Automation repo: PUT projects, DELETE singular binding, branches preview, webhook 401 ---
    let repo = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/automation-repos",
                &token,
                Some(serde_json::json!({
                    "name": format!("R3 repo {suffix}"),
                    "provider": "generic",
                    "remote_url": "https://github.com/acme/r3-demo.git",
                    "branch": "main",
                    "project_ids": [project_id]
                })),
            ))
            .await
            .expect("create automation repo"),
    )
    .await;
    let repo_id = repo["id"].as_str().expect("repo id").to_string();
    let set_projects = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/automation-repos/{repo_id}/projects"),
            &token,
            Some(serde_json::json!({
                "project_ids": [project_id],
                "default_project_id": project_id
            })),
        ))
        .await
        .expect("set repo projects");
    assert_eq!(set_projects.status(), StatusCode::OK);
    credit("PUT /api/v1/automation-repos/{id}/projects", 200);

    // Branches preview against a local GitHub-compatible mock.
    let mock_listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind branches mock");
    let mock_addr = mock_listener.local_addr().expect("mock addr");
    tokio::spawn(async move {
        let mock_app = axum::Router::new().route(
            "/api/v3/repos/{owner}/{repo}/branches",
            axum::routing::get(|| async {
                axum::Json(serde_json::json!([
                    { "name": "main", "commit": { "sha": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" } }
                ]))
            }),
        );
        axum::serve(mock_listener, mock_app)
            .await
            .expect("serve branches mock");
    });
    tokio::time::sleep(Duration::from_millis(30)).await;
    let branches = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/automation-repos/branches",
            &token,
            Some(serde_json::json!({
                "provider": "github",
                "remote_url": format!("http://{mock_addr}/acme/demo"),
                "token": "unused",
                "project_ids": [project_id]
            })),
        ))
        .await
        .expect("branches preview");
    assert_eq!(branches.status(), StatusCode::OK, "branches preview");
    credit("POST /api/v1/automation-repos/branches", 200);

    let wh_401 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/webhooks/automation-repos/{repo_id}"))
                .header(header::CONTENT_TYPE, "application/json")
                .header("X-GitHub-Event", "push")
                .body(Body::from(r#"{"ref":"refs/heads/main"}"#))
                .expect("automation webhook 401 request"),
        )
        .await
        .expect("automation webhook 401");
    assert_eq!(wh_401.status(), StatusCode::UNAUTHORIZED);
    credit("POST /api/v1/webhooks/automation-repos/{repo_id}", 401);

    let unbind = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            p("/automation-repo"),
            &token,
            None,
        ))
        .await
        .expect("delete project automation-repo");
    assert_eq!(unbind.status(), StatusCode::NO_CONTENT);
    credit("DELETE /api/v1/projects/{project_id}/automation-repo", 204);

    // --- Outbound webhook test + redeliver ---
    let owh = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/outbound-webhooks"),
                &token,
                Some(serde_json::json!({
                    "name": "r3-owh",
                    "url": "https://example.com/r3-hook",
                    "events": ["case.created"],
                    "format": "generic",
                    "enabled": true
                })),
            ))
            .await
            .expect("create outbound webhook r3"),
    )
    .await;
    let owh_id = owh
        .get("endpoint")
        .and_then(|e| e.get("id"))
        .or_else(|| owh.get("id"))
        .and_then(|v| v.as_str())
        .expect("outbound webhook id")
        .to_string();
    let owh_test = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            p(&format!("/outbound-webhooks/{owh_id}/test")),
            &token,
            None,
        ))
        .await
        .expect("outbound webhook test");
    assert_eq!(owh_test.status(), StatusCode::OK);
    credit(
        "POST /api/v1/projects/{project_id}/outbound-webhooks/{id}/test",
        200,
    );
    let owh_test_json = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p(&format!("/outbound-webhooks/{owh_id}/test")),
                &token,
                None,
            ))
            .await
            .expect("outbound webhook test again"),
    )
    .await;
    let delivery_id = owh_test_json["id"]
        .as_str()
        .expect("delivery id")
        .to_string();
    let redeliver = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            p(&format!(
                "/outbound-webhooks/deliveries/{delivery_id}/redeliver"
            )),
            &token,
            None,
        ))
        .await
        .expect("redeliver");
    assert_eq!(redeliver.status(), StatusCode::OK);
    credit(
        "POST /api/v1/projects/{project_id}/outbound-webhooks/deliveries/{delivery_id}/redeliver",
        200,
    );

    // --- Provider webhooks: create configs, credit 401 (bad sig) + 200 (good sig) ---
    // Build body/secret at runtime so CodeQL does not treat a byte literal as key material.
    let webhook_body = serde_json::json!({
        "action": "completed",
        "nonce": uuid::Uuid::new_v4().to_string(),
    })
    .to_string()
    .into_bytes();
    for provider in ["github", "gitea", "forgejo"] {
        let mut config = serde_json::json!({
            "token": format!("tok-{}", uuid::Uuid::new_v4().simple()),
            "owner": "acme",
            "repo": "demo",
            "workflow_id": "ci.yml"
        });
        if provider != "github" {
            config["base_url"] = serde_json::json!("http://127.0.0.1:9");
        }
        // Fresh UUID secret (same pattern as other suites) for HMAC signing below.
        let secret = uuid::Uuid::new_v4().to_string();
        let cfg = read_json(
            app.clone()
                .oneshot(json_request(
                    Method::POST,
                    p("/ci-configs"),
                    &token,
                    Some(serde_json::json!({
                        "provider": provider,
                        "name": format!("r3-{provider}"),
                        "webhook_secret": secret,
                        "config": config
                    })),
                ))
                .await
                .unwrap_or_else(|_| panic!("create {provider} ci config")),
        )
        .await;
        let cfg_id = cfg["id"].as_str().expect("cfg id").to_string();
        let bad = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri(format!("/api/v1/webhooks/{provider}/{cfg_id}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .header("X-GitHub-Event", "ping")
                    .header("X-Hub-Signature-256", "sha256=deadbeef")
                    .body(Body::from(webhook_body.clone()))
                    .expect("bad webhook"),
            )
            .await
            .expect("bad webhook response");
        assert_eq!(
            bad.status(),
            StatusCode::UNAUTHORIZED,
            "{provider} scoped 401"
        );
        credit(
            &format!("POST /api/v1/webhooks/{provider}/{{config_id}}"),
            401,
        );
        let bad_unscoped = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri(format!("/api/v1/webhooks/{provider}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .header("X-GitHub-Event", "ping")
                    .header("X-Hub-Signature-256", "sha256=deadbeef")
                    .body(Body::from(webhook_body.clone()))
                    .expect("bad unscoped webhook"),
            )
            .await
            .expect("bad unscoped webhook response");
        assert_eq!(
            bad_unscoped.status(),
            StatusCode::UNAUTHORIZED,
            "{provider} unscoped 401"
        );
        credit(&format!("POST /api/v1/webhooks/{provider}"), 401);
        let sig = {
            use hmac::{KeyInit, Mac};
            let mut mac =
                hmac::Hmac::<sha2::Sha256>::new_from_slice(secret.as_bytes()).expect("hmac key");
            mac.update(&webhook_body);
            format!("sha256={}", hex::encode(mac.finalize().into_bytes()))
        };
        let ok_scoped = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri(format!("/api/v1/webhooks/{provider}/{cfg_id}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .header("X-GitHub-Event", "ping")
                    .header("X-Hub-Signature-256", &sig)
                    .body(Body::from(webhook_body.clone()))
                    .expect("good scoped webhook"),
            )
            .await
            .expect("good scoped webhook response");
        assert_eq!(ok_scoped.status(), StatusCode::OK, "{provider} scoped 200");
        credit(
            &format!("POST /api/v1/webhooks/{provider}/{{config_id}}"),
            200,
        );
        let ok_unscoped = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri(format!("/api/v1/webhooks/{provider}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .header("X-GitHub-Event", "ping")
                    .header("X-Hub-Signature-256", &sig)
                    .body(Body::from(webhook_body.clone()))
                    .expect("good unscoped webhook"),
            )
            .await
            .expect("good unscoped webhook response");
        assert_eq!(
            ok_unscoped.status(),
            StatusCode::OK,
            "{provider} unscoped 200"
        );
        credit(&format!("POST /api/v1/webhooks/{provider}"), 200);
    }

    // GitLab scoped 401 with wrong token.
    let gl = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                p("/ci-configs"),
                &token,
                Some(serde_json::json!({
                    "provider": "gitlab",
                    "name": "r3-gitlab",
                    "webhook_secret": uuid::Uuid::new_v4().to_string(),
                    "config": {
                        "project_id": "42",
                        "trigger_token": format!("glptt-{}", uuid::Uuid::new_v4().simple()),
                        "base_url": "https://gitlab.example.com",
                        "ref": "main"
                    }
                })),
            ))
            .await
            .expect("create gitlab ci config"),
    )
    .await;
    let gl_id = gl["id"].as_str().expect("gitlab cfg id").to_string();
    let gl_401 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/webhooks/gitlab/{gl_id}"))
                .header(header::CONTENT_TYPE, "application/json")
                .header("X-Gitlab-Event", "Pipeline Hook")
                .header("X-Gitlab-Token", "wrong")
                .body(Body::from(
                    r#"{"object_kind":"pipeline","object_attributes":{"id":1,"status":"success"}}"#,
                ))
                .expect("gitlab 401 request"),
        )
        .await
        .expect("gitlab 401");
    assert_eq!(gl_401.status(), StatusCode::UNAUTHORIZED);
    credit("POST /api/v1/webhooks/gitlab/{config_id}", 401);

    // --- Backup policies + run get/download + restore upload ---
    // Prefer crate-local target/ over std::env::temp_dir() (shared, Semgrep-flagged).
    let backup_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../target/test-tmp")
        .join(format!("vulyk-r3-backup-{suffix}"));
    std::fs::create_dir_all(&backup_dir).expect("backup dir");
    std::env::set_var(
        "VULYK_CONTENT_BACKUP_DIR",
        backup_dir.to_string_lossy().as_ref(),
    );
    let dest = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/admin/backups/destinations",
                &token,
                Some(serde_json::json!({
                    "name": format!("R3 local {suffix}"),
                    "kind": "local",
                    "config": { "path": backup_dir.to_string_lossy() },
                    "enabled": true
                })),
            ))
            .await
            .expect("create backup destination"),
    )
    .await;
    let dest_id = dest["id"].as_str().expect("dest id").to_string();
    let policy = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/admin/backups/policies",
                &token,
                Some(serde_json::json!({
                    "destination_id": dest_id,
                    "project_id": project_id,
                    "schedule": "daily",
                    "enabled": true
                })),
            ))
            .await
            .expect("create backup policy"),
    )
    .await;
    credit("POST /api/v1/admin/backups/policies", 200);
    let policy_id = policy["id"].as_str().expect("policy id").to_string();
    let policy_patch = app
        .clone()
        .oneshot(json_request(
            Method::PATCH,
            format!("/api/v1/admin/backups/policies/{policy_id}"),
            &token,
            Some(serde_json::json!({ "enabled": false })),
        ))
        .await
        .expect("patch backup policy");
    assert_eq!(policy_patch.status(), StatusCode::OK);
    credit("PATCH /api/v1/admin/backups/policies/{id}", 200);
    let run = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/admin/backups/run",
                &token,
                Some(serde_json::json!({
                    "destination_id": dest_id,
                    "project_id": project_id,
                    "pack_mode": "zip",
                    "include_attachments": false
                })),
            ))
            .await
            .expect("manual backup run"),
    )
    .await;
    let run_id = run["id"].as_str().expect("backup run id").to_string();
    let run_get = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/admin/backups/runs/{run_id}"),
            &token,
            None,
        ))
        .await
        .expect("get backup run");
    assert_eq!(run_get.status(), StatusCode::OK);
    credit("GET /api/v1/admin/backups/runs/{id}", 200);
    let run_dl = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/admin/backups/runs/{run_id}/download"),
            &token,
            None,
        ))
        .await
        .expect("download backup run");
    assert_eq!(run_dl.status(), StatusCode::OK);
    credit("GET /api/v1/admin/backups/runs/{id}/download", 200);
    let zip_bytes = run_dl
        .into_body()
        .collect()
        .await
        .expect("collect zip")
        .to_bytes();
    assert!(!zip_bytes.is_empty());
    let restore_upload = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/admin/backups/restore/upload?dry_run=true&mode=new_project&new_project_key=R3U{suffix}"
                ))
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/octet-stream")
                .body(Body::from(zip_bytes))
                .expect("restore upload request"),
        )
        .await
        .expect("restore upload");
    assert_eq!(restore_upload.status(), StatusCode::OK);
    credit("POST /api/v1/admin/backups/restore/upload", 200);
    let policy_del = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/admin/backups/policies/{policy_id}"),
            &token,
            None,
        ))
        .await
        .expect("delete backup policy");
    assert_eq!(policy_del.status(), StatusCode::NO_CONTENT);
    credit("DELETE /api/v1/admin/backups/policies/{id}", 204);

    // --- Updates job GET via seeded row ---
    let job_id = uuid::Uuid::new_v4();
    sqlx::query(
        r#"INSERT INTO update_jobs (id, target_version, status, progress, message, log_text)
           VALUES ($1, '0.0.0-coverage', 'succeeded', 100, 'ok', '')"#,
    )
    .bind(job_id)
    .execute(&pool)
    .await
    .expect("insert update job");
    let job_get = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/admin/updates/jobs/{job_id}"),
            &token,
            None,
        ))
        .await
        .expect("get update job");
    assert_eq!(job_get.status(), StatusCode::OK);
    credit("GET /api/v1/admin/updates/jobs/{job_id}", 200);

    // --- Auth bootstrap 409 (users already exist) ---
    let bootstrap_409 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/bootstrap")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "email": format!("bootstrap-{suffix}@example.com"),
                        "password": format!("Bootstrap-{suffix}-Aa1!"),
                        "display_name": "Bootstrap"
                    }))
                    .expect("bootstrap body"),
                ))
                .expect("bootstrap request"),
        )
        .await
        .expect("bootstrap response");
    assert_eq!(bootstrap_409.status(), StatusCode::CONFLICT);
    credit("POST /api/v1/auth/bootstrap", 409);

    // --- Setup complete 403 / 200 / 409 ---
    let setup_token_raw = format!("vulyk_setup_{suffix}");
    let setup_token_hash = vulyk_api::auth::hash_secret(&setup_token_raw);
    sqlx::query(
        r#"INSERT INTO system_settings (key, value) VALUES ('setup_completed', 'false'::jsonb)
           ON CONFLICT (key) DO UPDATE SET value = 'false'::jsonb"#,
    )
    .execute(&pool)
    .await
    .expect("mark setup incomplete");
    sqlx::query("DELETE FROM setup_tokens")
        .execute(&pool)
        .await
        .ok();
    sqlx::query("INSERT INTO setup_tokens (token_hash) VALUES ($1)")
        .bind(&setup_token_hash)
        .execute(&pool)
        .await
        .expect("insert setup token");
    let setup_403 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/setup/complete")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "setup_token": "invalid-token",
                        "email": format!("setup403-{suffix}@example.com"),
                        "password": format!("SetupPass-{suffix}-Aa1!"),
                        "display_name": "Setup Forbidden",
                        "seed_sample": false
                    }))
                    .expect("setup 403 body"),
                ))
                .expect("setup 403 request"),
        )
        .await
        .expect("setup 403");
    assert_eq!(setup_403.status(), StatusCode::FORBIDDEN);
    credit("POST /api/v1/setup/complete", 403);
    let setup_200 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/setup/complete")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "setup_token": setup_token_raw,
                        "email": format!("setup200-{suffix}@example.com"),
                        "password": format!("SetupPass-{suffix}-Aa1!"),
                        "display_name": "Setup Ok",
                        "seed_sample": false
                    }))
                    .expect("setup 200 body"),
                ))
                .expect("setup 200 request"),
        )
        .await
        .expect("setup 200");
    assert_eq!(setup_200.status(), StatusCode::OK);
    credit("POST /api/v1/setup/complete", 200);
    let setup_409 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/setup/complete")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "setup_token": "anything",
                        "email": format!("setup409-{suffix}@example.com"),
                        "password": format!("SetupPass-{suffix}-Aa1!"),
                        "display_name": "Setup Conflict",
                        "seed_sample": false
                    }))
                    .expect("setup 409 body"),
                ))
                .expect("setup 409 request"),
        )
        .await
        .expect("setup 409");
    assert_eq!(setup_409.status(), StatusCode::CONFLICT);
    credit("POST /api/v1/setup/complete", 409);

    // --- MFA totp disable 204 ---
    let mfa_password = format!("MfaDisable-{suffix}-Aa1!");
    let mfa_email = format!("mfa-dis-{suffix}@example.com");
    let mfa_user_id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO users (
               email, display_name, password_hash, is_system_admin, must_change_password
           ) VALUES ($1, 'MFA Disable', $2, FALSE, FALSE)
           RETURNING id"#,
    )
    .bind(&mfa_email)
    .bind(vulyk_api::auth::hash_password(&mfa_password).expect("hash mfa password"))
    .fetch_one(&pool)
    .await
    .expect("insert mfa user");
    let mfa_token = vulyk_api::auth::issue_jwt(
        mfa_user_id,
        &mfa_email,
        false,
        "api-coverage-test-jwt-secret",
        1,
    )
    .expect("mfa jwt");
    let setup = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/auth/mfa/totp/setup",
                &mfa_token,
                None,
            ))
            .await
            .expect("mfa setup"),
    )
    .await;
    let secret_b32 = setup["secret"].as_str().expect("mfa secret");
    let secret = vulyk_api::auth::totp::secret_from_base32(secret_b32).expect("decode secret");
    let now = chrono::Utc::now().timestamp() as u64;
    let code = vulyk_api::auth::totp::code_at(&secret, now).expect("totp code");
    let confirm = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/auth/mfa/totp/confirm",
            &mfa_token,
            Some(serde_json::json!({ "code": code })),
        ))
        .await
        .expect("mfa confirm");
    assert_eq!(confirm.status(), StatusCode::OK);
    let code2 = vulyk_api::auth::totp::code_at(&secret, chrono::Utc::now().timestamp() as u64)
        .expect("totp code 2");
    let disable = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/auth/mfa/totp/disable",
            &mfa_token,
            Some(serde_json::json!({
                "password": mfa_password,
                "code": code2
            })),
        ))
        .await
        .expect("mfa disable");
    assert_eq!(disable.status(), StatusCode::NO_CONTENT);
    credit("POST /api/v1/auth/mfa/totp/disable", 204);

    // Admin backups 4xx docs.
    let member_token = {
        let email = format!("r3-nonadmin-{suffix}@example.com");
        let password = format!("NonAdmin-{suffix}-Aa1!");
        let user_id: uuid::Uuid = sqlx::query_scalar(
            r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
               VALUES ($1, 'R3 NonAdmin', $2, FALSE) RETURNING id"#,
        )
        .bind(&email)
        .bind(vulyk_api::auth::hash_password(&password).expect("hash"))
        .fetch_one(&pool)
        .await
        .expect("insert non-admin");
        vulyk_api::auth::issue_jwt(user_id, &email, false, "api-coverage-test-jwt-secret", 1)
            .expect("issue non-admin JWT")
    };
    let ghost_dest = uuid::Uuid::new_v4();
    let ghost_policy = uuid::Uuid::new_v4();
    let ghost_run = uuid::Uuid::new_v4();

    for (method, path, op, body) in [
        (
            Method::GET,
            "/api/v1/admin/backups/destinations".to_string(),
            "GET /api/v1/admin/backups/destinations",
            None,
        ),
        (
            Method::POST,
            "/api/v1/admin/backups/destinations".to_string(),
            "POST /api/v1/admin/backups/destinations",
            Some(serde_json::json!({
                "name": "denied",
                "kind": "local",
                "config": { "path": "/tmp" }
            })),
        ),
        (
            Method::GET,
            format!("/api/v1/admin/backups/destinations/{ghost_dest}"),
            "GET /api/v1/admin/backups/destinations/{id}",
            None,
        ),
        (
            Method::PATCH,
            format!("/api/v1/admin/backups/destinations/{ghost_dest}"),
            "PATCH /api/v1/admin/backups/destinations/{id}",
            Some(serde_json::json!({ "name": "x" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/admin/backups/destinations/{ghost_dest}"),
            "DELETE /api/v1/admin/backups/destinations/{id}",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/admin/backups/destinations/{ghost_dest}/test"),
            "POST /api/v1/admin/backups/destinations/{id}/test",
            None,
        ),
        (
            Method::GET,
            "/api/v1/admin/backups/policies".to_string(),
            "GET /api/v1/admin/backups/policies",
            None,
        ),
        (
            Method::POST,
            "/api/v1/admin/backups/policies".to_string(),
            "POST /api/v1/admin/backups/policies",
            Some(serde_json::json!({
                "destination_id": ghost_dest,
                "schedule": "daily"
            })),
        ),
        (
            Method::PATCH,
            format!("/api/v1/admin/backups/policies/{ghost_policy}"),
            "PATCH /api/v1/admin/backups/policies/{id}",
            Some(serde_json::json!({ "enabled": false })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/admin/backups/policies/{ghost_policy}"),
            "DELETE /api/v1/admin/backups/policies/{id}",
            None,
        ),
        (
            Method::POST,
            "/api/v1/admin/backups/run".to_string(),
            "POST /api/v1/admin/backups/run",
            Some(serde_json::json!({
                "destination_id": ghost_dest,
                "pack_mode": "zip"
            })),
        ),
        (
            Method::GET,
            "/api/v1/admin/backups/runs".to_string(),
            "GET /api/v1/admin/backups/runs",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/admin/backups/runs/{ghost_run}"),
            "GET /api/v1/admin/backups/runs/{id}",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/admin/backups/runs/{ghost_run}/download"),
            "GET /api/v1/admin/backups/runs/{id}/download",
            None,
        ),
        (
            Method::POST,
            "/api/v1/admin/backups/restore".to_string(),
            "POST /api/v1/admin/backups/restore",
            Some(serde_json::json!({ "dry_run": true })),
        ),
        (
            Method::POST,
            "/api/v1/admin/backups/restore/upload".to_string(),
            "POST /api/v1/admin/backups/restore/upload",
            None,
        ),
    ] {
        let resp = if op == "POST /api/v1/admin/backups/restore/upload" {
            app.clone()
                .oneshot(
                    Request::builder()
                        .method(Method::POST)
                        .uri("/api/v1/admin/backups/restore/upload?dry_run=true")
                        .header(header::AUTHORIZATION, format!("Bearer {member_token}"))
                        .header(header::CONTENT_TYPE, "application/octet-stream")
                        .body(Body::from(vec![1u8, 2, 3]))
                        .expect("upload forbidden request"),
                )
                .await
                .expect("restore upload as non-admin")
        } else {
            app.clone()
                .oneshot(json_request(method, path, &member_token, body))
                .await
                .expect("backup op as non-admin")
        };
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let create_dest_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/backups/destinations",
            &token,
            Some(serde_json::json!({
                "name": "bad",
                "kind": "ftp",
                "config": {}
            })),
        ))
        .await
        .expect("create dest bad kind");
    assert_eq!(create_dest_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/admin/backups/destinations", 400);

    let get_dest_404 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/admin/backups/destinations/{ghost_dest}"),
            &token,
            None,
        ))
        .await
        .expect("get missing dest");
    assert_eq!(get_dest_404.status(), StatusCode::NOT_FOUND);
    credit("GET /api/v1/admin/backups/destinations/{id}", 404);

    let patch_dest_404 = app
        .clone()
        .oneshot(json_request(
            Method::PATCH,
            format!("/api/v1/admin/backups/destinations/{ghost_dest}"),
            &token,
            Some(serde_json::json!({ "name": "x" })),
        ))
        .await
        .expect("patch missing dest");
    assert_eq!(patch_dest_404.status(), StatusCode::NOT_FOUND);
    credit("PATCH /api/v1/admin/backups/destinations/{id}", 404);

    let del_dest_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/admin/backups/destinations/{ghost_dest}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing dest");
    assert_eq!(del_dest_404.status(), StatusCode::NOT_FOUND);
    credit("DELETE /api/v1/admin/backups/destinations/{id}", 404);

    let create_pol_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/backups/policies",
            &token,
            Some(serde_json::json!({
                "destination_id": ghost_dest,
                "schedule": "weekly"
            })),
        ))
        .await
        .expect("create policy bad schedule");
    assert_eq!(create_pol_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/admin/backups/policies", 400);

    let create_pol_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/backups/policies",
            &token,
            Some(serde_json::json!({
                "destination_id": ghost_dest,
                "schedule": "daily"
            })),
        ))
        .await
        .expect("create policy missing dest");
    assert_eq!(create_pol_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/admin/backups/policies", 404);

    let patch_pol_404 = app
        .clone()
        .oneshot(json_request(
            Method::PATCH,
            format!("/api/v1/admin/backups/policies/{ghost_policy}"),
            &token,
            Some(serde_json::json!({ "enabled": false })),
        ))
        .await
        .expect("patch missing policy");
    assert_eq!(patch_pol_404.status(), StatusCode::NOT_FOUND);
    credit("PATCH /api/v1/admin/backups/policies/{id}", 404);

    let del_pol_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/admin/backups/policies/{ghost_policy}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing policy");
    assert_eq!(del_pol_404.status(), StatusCode::NOT_FOUND);
    credit("DELETE /api/v1/admin/backups/policies/{id}", 404);

    // Reuse destination from earlier r3 success path if still present; else create.
    let dest_id = {
        let listed = read_json(
            app.clone()
                .oneshot(json_request(
                    Method::GET,
                    "/api/v1/admin/backups/destinations",
                    &token,
                    None,
                ))
                .await
                .expect("list destinations"),
        )
        .await;
        listed
            .as_array()
            .and_then(|a| a.first())
            .and_then(|d| d["id"].as_str())
            .map(str::to_string)
            .unwrap_or_else(|| {
                panic!("expected an existing backup destination from earlier r3 credits")
            })
    };

    // Need a real policy id for schedule validation after load.
    let pol = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/admin/backups/policies",
                &token,
                Some(serde_json::json!({
                    "destination_id": dest_id,
                    "schedule": "manual_only"
                })),
            ))
            .await
            .expect("create policy for 400"),
    )
    .await;
    let pid = pol["id"].as_str().expect("policy id").to_string();
    let patch_pol_400 = app
        .clone()
        .oneshot(json_request(
            Method::PATCH,
            format!("/api/v1/admin/backups/policies/{pid}"),
            &token,
            Some(serde_json::json!({ "schedule": "weekly" })),
        ))
        .await
        .expect("patch policy bad schedule");
    assert_eq!(patch_pol_400.status(), StatusCode::BAD_REQUEST);
    credit("PATCH /api/v1/admin/backups/policies/{id}", 400);
    let _ = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/admin/backups/policies/{pid}"),
            &token,
            None,
        ))
        .await;

    let run_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/backups/run",
            &token,
            Some(serde_json::json!({
                "destination_id": dest_id,
                "pack_mode": "tar"
            })),
        ))
        .await
        .expect("run bad pack_mode");
    assert_eq!(run_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/admin/backups/run", 400);

    let run_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/backups/run",
            &token,
            Some(serde_json::json!({
                "destination_id": ghost_dest,
                "pack_mode": "zip"
            })),
        ))
        .await
        .expect("run missing dest");
    assert_eq!(run_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/admin/backups/run", 404);

    let get_run_404 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/admin/backups/runs/{ghost_run}"),
            &token,
            None,
        ))
        .await
        .expect("get missing run");
    assert_eq!(get_run_404.status(), StatusCode::NOT_FOUND);
    credit("GET /api/v1/admin/backups/runs/{id}", 404);

    let dl_404 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/admin/backups/runs/{ghost_run}/download"),
            &token,
            None,
        ))
        .await
        .expect("download missing run");
    assert_eq!(dl_404.status(), StatusCode::NOT_FOUND);
    credit("GET /api/v1/admin/backups/runs/{id}/download", 404);

    // Failed run → download 400 (status != success).
    let failed_run_id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO backup_runs
           (destination_id, status, trigger, started_at, finished_at, error)
           VALUES ($1, 'failed', 'manual', NOW(), NOW(), 'boom')
           RETURNING id"#,
    )
    .bind(uuid::Uuid::parse_str(&dest_id).expect("dest uuid"))
    .fetch_one(&pool)
    .await
    .expect("insert failed run");
    let dl_400 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/admin/backups/runs/{failed_run_id}/download"),
            &token,
            None,
        ))
        .await
        .expect("download failed run");
    assert_eq!(dl_400.status(), StatusCode::BAD_REQUEST);
    credit("GET /api/v1/admin/backups/runs/{id}/download", 400);

    let restore_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/backups/restore",
            &token,
            Some(serde_json::json!({ "dry_run": true })),
        ))
        .await
        .expect("restore missing archive");
    assert_eq!(restore_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/admin/backups/restore", 400);

    let restore_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/backups/restore",
            &token,
            Some(serde_json::json!({
                "run_id": ghost_run,
                "dry_run": true
            })),
        ))
        .await
        .expect("restore missing run");
    assert_eq!(restore_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/admin/backups/restore", 404);

    let upload_400 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/admin/backups/restore/upload?dry_run=true")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/octet-stream")
                .body(Body::empty())
                .expect("empty upload request"),
        )
        .await
        .expect("empty restore upload");
    assert_eq!(upload_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/admin/backups/restore/upload", 400);

    // LLM project-scoped + catalog 4xx docs.
    let member_token = {
        let email = format!("r3-llm-nonadmin-{suffix}@example.com");
        let password = format!("NonAdmin-{suffix}-Aa1!");
        let user_id: uuid::Uuid = sqlx::query_scalar(
            r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
               VALUES ($1, 'R3 LLM NonAdmin', $2, FALSE) RETURNING id"#,
        )
        .bind(&email)
        .bind(vulyk_api::auth::hash_password(&password).expect("hash"))
        .fetch_one(&pool)
        .await
        .expect("insert non-admin");
        vulyk_api::auth::issue_jwt(user_id, &email, false, "api-coverage-test-jwt-secret", 1)
            .expect("issue non-admin JWT")
    };
    let missing_project = uuid::Uuid::new_v4();
    let ghost_config = uuid::Uuid::new_v4();
    let ghost_preset = uuid::Uuid::new_v4();
    let ghost_case = uuid::Uuid::new_v4();
    let ghost_repo = uuid::Uuid::new_v4();

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/llm/configs"),
            "GET /api/v1/projects/{project_id}/llm/configs",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/configs"),
            "POST /api/v1/projects/{project_id}/llm/configs",
            Some(serde_json::json!({
                "provider": "mock",
                "name": "denied"
            })),
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/llm/configs/{ghost_config}"),
            "GET /api/v1/projects/{project_id}/llm/configs/{config_id}",
            None,
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{project_id}/llm/configs/{ghost_config}"),
            "PUT /api/v1/projects/{project_id}/llm/configs/{config_id}",
            Some(serde_json::json!({ "name": "x" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/llm/configs/{ghost_config}"),
            "DELETE /api/v1/projects/{project_id}/llm/configs/{config_id}",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/llm/context-presets"),
            "GET /api/v1/projects/{project_id}/llm/context-presets",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/llm/context-presets/{ghost_preset}"),
            "GET /api/v1/projects/{project_id}/llm/context-presets/{preset_id}",
            None,
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/llm/context-presets/{ghost_preset}"),
            "DELETE /api/v1/projects/{project_id}/llm/context-presets/{preset_id}",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{project_id}/llm/review-queue"),
            "GET /api/v1/projects/{project_id}/llm/review-queue",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/review-queue/bulk"),
            "POST /api/v1/projects/{project_id}/llm/review-queue/bulk",
            Some(serde_json::json!({ "action": "accept", "items": [] })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/ask"),
            "POST /api/v1/projects/{project_id}/llm/ask",
            Some(serde_json::json!({ "question": "hi" })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/chat"),
            "POST /api/v1/projects/{project_id}/llm/chat",
            Some(serde_json::json!({ "message": "hi" })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/chat/confirm"),
            "POST /api/v1/projects/{project_id}/llm/chat/confirm",
            Some(serde_json::json!({
                "proposal": {
                    "placement": {
                        "project_id": project_id,
                        "folder_id": null,
                        "folder_path": "/",
                        "new_folder_name": null,
                        "reason": "test"
                    },
                    "cases": [],
                    "requirements": [],
                    "links": []
                }
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/context-preview"),
            "POST /api/v1/projects/{project_id}/llm/context-preview",
            Some(serde_json::json!({})),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/generate-cases"),
            "POST /api/v1/projects/{project_id}/llm/generate-cases",
            Some(serde_json::json!({})),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/generate-code"),
            "POST /api/v1/projects/{project_id}/llm/generate-code",
            Some(serde_json::json!({
                "case_ids": [ghost_case],
                "framework": "playwright"
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/diff-preview"),
            "POST /api/v1/projects/{project_id}/llm/diff-preview",
            Some(serde_json::json!({
                "repo_id": ghost_repo,
                "pull_number": 1
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/generate-cases-from-diff"),
            "POST /api/v1/projects/{project_id}/llm/generate-cases-from-diff",
            Some(serde_json::json!({
                "repo_id": ghost_repo,
                "pull_number": 1
            })),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("llm op as non-member");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    for (method, path, op, body) in [
        (
            Method::GET,
            format!("/api/v1/projects/{missing_project}/llm/configs"),
            "GET /api/v1/projects/{project_id}/llm/configs",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{missing_project}/llm/configs"),
            "POST /api/v1/projects/{project_id}/llm/configs",
            Some(serde_json::json!({ "provider": "mock", "name": "x" })),
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{missing_project}/llm/configs/{ghost_config}"),
            "GET /api/v1/projects/{project_id}/llm/configs/{config_id}",
            None,
        ),
        (
            Method::PUT,
            format!("/api/v1/projects/{missing_project}/llm/configs/{ghost_config}"),
            "PUT /api/v1/projects/{project_id}/llm/configs/{config_id}",
            Some(serde_json::json!({ "name": "x" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/projects/{missing_project}/llm/configs/{ghost_config}"),
            "DELETE /api/v1/projects/{project_id}/llm/configs/{config_id}",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{missing_project}/llm/context-presets"),
            "GET /api/v1/projects/{project_id}/llm/context-presets",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/projects/{missing_project}/llm/review-queue"),
            "GET /api/v1/projects/{project_id}/llm/review-queue",
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{missing_project}/llm/review-queue/bulk"),
            "POST /api/v1/projects/{project_id}/llm/review-queue/bulk",
            Some(serde_json::json!({ "action": "accept", "items": [] })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{missing_project}/llm/ask"),
            "POST /api/v1/projects/{project_id}/llm/ask",
            Some(serde_json::json!({ "question": "hi" })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{missing_project}/llm/chat"),
            "POST /api/v1/projects/{project_id}/llm/chat",
            Some(serde_json::json!({ "message": "hi" })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{missing_project}/llm/chat/confirm"),
            "POST /api/v1/projects/{project_id}/llm/chat/confirm",
            Some(serde_json::json!({
                "proposal": {
                    "placement": {
                        "project_id": missing_project,
                        "folder_id": null,
                        "folder_path": "/",
                        "new_folder_name": null,
                        "reason": "test"
                    },
                    "cases": [],
                    "requirements": [],
                    "links": []
                }
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{missing_project}/llm/context-preview"),
            "POST /api/v1/projects/{project_id}/llm/context-preview",
            Some(serde_json::json!({})),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{missing_project}/llm/generate-cases"),
            "POST /api/v1/projects/{project_id}/llm/generate-cases",
            Some(serde_json::json!({})),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{missing_project}/llm/generate-code"),
            "POST /api/v1/projects/{project_id}/llm/generate-code",
            Some(serde_json::json!({
                "case_ids": [ghost_case],
                "framework": "playwright"
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{missing_project}/llm/diff-preview"),
            "POST /api/v1/projects/{project_id}/llm/diff-preview",
            Some(serde_json::json!({
                "repo_id": ghost_repo,
                "pull_number": 1
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/projects/{missing_project}/llm/generate-cases-from-diff"),
            "POST /api/v1/projects/{project_id}/llm/generate-cases-from-diff",
            Some(serde_json::json!({
                "repo_id": ghost_repo,
                "pull_number": 1
            })),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &token, body))
            .await
            .expect("llm op missing project");
        assert_eq!(resp.status(), StatusCode::NOT_FOUND, "{op}");
        credit(op, 404);
    }

    let get_cfg_404 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/projects/{project_id}/llm/configs/{ghost_config}"),
            &token,
            None,
        ))
        .await
        .expect("get missing config");
    assert_eq!(get_cfg_404.status(), StatusCode::NOT_FOUND);
    credit(
        "GET /api/v1/projects/{project_id}/llm/configs/{config_id}",
        404,
    );

    let put_cfg_404 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/projects/{project_id}/llm/configs/{ghost_config}"),
            &token,
            Some(serde_json::json!({ "name": "x" })),
        ))
        .await
        .expect("put missing config");
    assert_eq!(put_cfg_404.status(), StatusCode::NOT_FOUND);
    credit(
        "PUT /api/v1/projects/{project_id}/llm/configs/{config_id}",
        404,
    );

    let del_cfg_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/llm/configs/{ghost_config}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing config");
    assert_eq!(del_cfg_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/llm/configs/{config_id}",
        404,
    );

    let get_preset_404 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/projects/{project_id}/llm/context-presets/{ghost_preset}"),
            &token,
            None,
        ))
        .await
        .expect("get missing preset");
    assert_eq!(get_preset_404.status(), StatusCode::NOT_FOUND);
    credit(
        "GET /api/v1/projects/{project_id}/llm/context-presets/{preset_id}",
        404,
    );

    let del_preset_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/projects/{project_id}/llm/context-presets/{ghost_preset}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing preset");
    assert_eq!(del_preset_404.status(), StatusCode::NOT_FOUND);
    credit(
        "DELETE /api/v1/projects/{project_id}/llm/context-presets/{preset_id}",
        404,
    );

    let create_cfg_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/configs"),
            &token,
            Some(serde_json::json!({
                "provider": "not-a-provider",
                "name": "x"
            })),
        ))
        .await
        .expect("create config bad provider");
    assert_eq!(create_cfg_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/projects/{project_id}/llm/configs", 400);

    let ask_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/ask"),
            &token,
            Some(serde_json::json!({ "question": "   " })),
        ))
        .await
        .expect("ask empty question");
    assert_eq!(ask_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/projects/{project_id}/llm/ask", 400);

    let chat_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/chat"),
            &token,
            Some(serde_json::json!({ "message": "" })),
        ))
        .await
        .expect("chat empty message");
    assert_eq!(chat_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/projects/{project_id}/llm/chat", 400);

    let confirm_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/chat/confirm"),
            &token,
            Some(serde_json::json!({
                "proposal": {
                    "placement": {
                        "project_id": project_id,
                        "folder_id": null,
                        "folder_path": "/",
                        "new_folder_name": null,
                        "reason": "test"
                    },
                    "cases": [{ "title": "", "steps": [] }],
                    "requirements": [],
                    "links": []
                }
            })),
        ))
        .await
        .expect("confirm empty title");
    assert_eq!(confirm_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/projects/{project_id}/llm/chat/confirm", 400);

    let preview_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/context-preview"),
            &token,
            Some(serde_json::json!({ "repo_id": ghost_repo })),
        ))
        .await
        .expect("context-preview unlinked repo");
    assert_eq!(preview_400.status(), StatusCode::BAD_REQUEST);
    credit(
        "POST /api/v1/projects/{project_id}/llm/context-preview",
        400,
    );

    let gen_cases_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/generate-cases"),
            &token,
            Some(serde_json::json!({})),
        ))
        .await
        .expect("generate-cases empty context");
    assert_eq!(gen_cases_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/projects/{project_id}/llm/generate-cases", 400);

    let gen_code_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/generate-code"),
            &token,
            Some(serde_json::json!({
                "case_ids": [],
                "framework": "playwright"
            })),
        ))
        .await
        .expect("generate-code empty cases");
    assert_eq!(gen_code_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/projects/{project_id}/llm/generate-code", 400);

    // Fresh linked repo: earlier DELETE /automation-repo removed the R3 demo repo.
    // Missing head_ref/pull_number → 400; unknown repo_id → 404 via load_repo_by_id.
    let linked_repo = read_json(
        app.clone()
            .oneshot(json_request(
                Method::POST,
                "/api/v1/automation-repos",
                &token,
                Some(serde_json::json!({
                    "name": format!("R3 LLM Diff {suffix}"),
                    "provider": "generic",
                    "remote_url": "https://github.com/acme/llm-diff.git",
                    "branch": "main",
                    "project_ids": [project_id]
                })),
            ))
            .await
            .expect("create linked repo for llm diff 400"),
    )
    .await;
    let linked_repo_id = linked_repo["id"]
        .as_str()
        .expect("linked repo id")
        .to_string();

    let diff_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/diff-preview"),
            &token,
            Some(serde_json::json!({ "repo_id": linked_repo_id })),
        ))
        .await
        .expect("diff-preview missing head");
    assert_eq!(diff_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/projects/{project_id}/llm/diff-preview", 400);

    let gen_diff_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/generate-cases-from-diff"),
            &token,
            Some(serde_json::json!({ "repo_id": linked_repo_id })),
        ))
        .await
        .expect("generate-from-diff missing head");
    assert_eq!(gen_diff_400.status(), StatusCode::BAD_REQUEST);
    credit(
        "POST /api/v1/projects/{project_id}/llm/generate-cases-from-diff",
        400,
    );

    let diff_repo_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/diff-preview"),
            &token,
            Some(serde_json::json!({
                "repo_id": ghost_repo,
                "pull_number": 1
            })),
        ))
        .await
        .expect("diff-preview missing repo");
    assert_eq!(diff_repo_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/llm/diff-preview", 404);

    let gen_diff_repo_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/generate-cases-from-diff"),
            &token,
            Some(serde_json::json!({
                "repo_id": ghost_repo,
                "pull_number": 1
            })),
        ))
        .await
        .expect("generate-from-diff missing repo");
    assert_eq!(gen_diff_repo_404.status(), StatusCode::NOT_FOUND);
    credit(
        "POST /api/v1/projects/{project_id}/llm/generate-cases-from-diff",
        404,
    );

    let bulk_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/review-queue/bulk"),
            &token,
            Some(serde_json::json!({ "action": "nope", "items": [] })),
        ))
        .await
        .expect("bulk bad action");
    assert_eq!(bulk_400.status(), StatusCode::BAD_REQUEST);
    credit(
        "POST /api/v1/projects/{project_id}/llm/review-queue/bulk",
        400,
    );

    // Resource 404s that need real project + ghost ids (presets/config already above).
    let gen_code_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/generate-code"),
            &token,
            Some(serde_json::json!({
                "case_ids": [ghost_case],
                "framework": "playwright"
            })),
        ))
        .await
        .expect("generate-code missing case");
    assert_eq!(gen_code_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/llm/generate-code", 404);

    let ask_cfg_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/ask"),
            &token,
            Some(serde_json::json!({
                "question": "hi",
                "config_id": ghost_config
            })),
        ))
        .await
        .expect("ask missing config");
    assert_eq!(ask_cfg_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/llm/ask", 404);

    let chat_cfg_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/chat"),
            &token,
            Some(serde_json::json!({
                "message": "hi",
                "config_id": ghost_config
            })),
        ))
        .await
        .expect("chat missing config");
    assert_eq!(chat_cfg_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/llm/chat", 404);

    let gen_cases_404 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            format!("/api/v1/projects/{project_id}/llm/generate-cases"),
            &token,
            Some(serde_json::json!({
                "config_id": ghost_config,
                "requirements_text": "login works"
            })),
        ))
        .await
        .expect("generate-cases missing config");
    assert_eq!(gen_cases_404.status(), StatusCode::NOT_FOUND);
    credit("POST /api/v1/projects/{project_id}/llm/generate-cases", 404);

    // Admin integrations / invites / settings / SSO 4xx docs.
    let ghost_integration = uuid::Uuid::new_v4();
    for (method, path, op, body) in [
        (
            Method::GET,
            "/api/v1/admin/integrations".to_string(),
            "GET /api/v1/admin/integrations",
            None,
        ),
        (
            Method::POST,
            "/api/v1/admin/integrations".to_string(),
            "POST /api/v1/admin/integrations",
            Some(serde_json::json!({
                "kind": "jira",
                "name": "denied"
            })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/admin/integrations/{ghost_integration}"),
            "DELETE /api/v1/admin/integrations/{id}",
            None,
        ),
        (
            Method::GET,
            "/api/v1/admin/invites?status=pending".to_string(),
            "GET /api/v1/admin/invites",
            None,
        ),
        (
            Method::POST,
            "/api/v1/admin/invites".to_string(),
            "POST /api/v1/admin/invites",
            Some(serde_json::json!({ "email": "denied@example.com" })),
        ),
        (
            Method::DELETE,
            format!("/api/v1/admin/invites/{ghost_integration}"),
            "DELETE /api/v1/admin/invites/{id}",
            None,
        ),
        (
            Method::GET,
            "/api/v1/admin/settings".to_string(),
            "GET /api/v1/admin/settings",
            None,
        ),
        (
            Method::PUT,
            "/api/v1/admin/settings".to_string(),
            "PUT /api/v1/admin/settings",
            Some(serde_json::json!({ "instance_name": "denied" })),
        ),
        (
            Method::GET,
            "/api/v1/admin/sso/providers".to_string(),
            "GET /api/v1/admin/sso/providers",
            None,
        ),
        (
            Method::PUT,
            format!("/api/v1/admin/sso/providers/{ghost_integration}"),
            "PUT /api/v1/admin/sso/providers/{id}",
            Some(serde_json::json!({ "display_name": "denied" })),
        ),
        (
            Method::PATCH,
            format!("/api/v1/admin/sso/providers/{ghost_integration}"),
            "PATCH /api/v1/admin/sso/providers/{id}",
            Some(serde_json::json!({ "display_name": "denied" })),
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("admin op as non-admin");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    let create_integ_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/integrations",
            &token,
            Some(serde_json::json!({
                "kind": "  ",
                "name": "x"
            })),
        ))
        .await
        .expect("create integration empty kind");
    assert_eq!(create_integ_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/admin/integrations", 400);

    let del_integ_404 = app
        .clone()
        .oneshot(json_request(
            Method::DELETE,
            format!("/api/v1/admin/integrations/{ghost_integration}"),
            &token,
            None,
        ))
        .await
        .expect("delete missing integration");
    assert_eq!(del_integ_404.status(), StatusCode::NOT_FOUND);
    credit("DELETE /api/v1/admin/integrations/{id}", 404);

    let list_invites_400 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            "/api/v1/admin/invites?status=nope",
            &token,
            None,
        ))
        .await
        .expect("list invites bad status");
    assert_eq!(list_invites_400.status(), StatusCode::BAD_REQUEST);
    credit("GET /api/v1/admin/invites", 400);

    let create_invite_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/invites",
            &token,
            Some(serde_json::json!({ "email": "not-an-email" })),
        ))
        .await
        .expect("create invite bad email");
    assert_eq!(create_invite_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/admin/invites", 400);

    let put_settings_400 = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            "/api/v1/admin/settings",
            &token,
            Some(serde_json::json!({ "default_theme": "not-a-theme" })),
        ))
        .await
        .expect("put settings bad theme");
    assert_eq!(put_settings_400.status(), StatusCode::BAD_REQUEST);
    credit("PUT /api/v1/admin/settings", 400);

    // Admin updates 4xx docs (401 via unauthenticated sweep).
    let member_token = {
        let email = format!("r3-updates-nonadmin-{suffix}@example.com");
        let password = format!("NonAdmin-{suffix}-Aa1!");
        let user_id: uuid::Uuid = sqlx::query_scalar(
            r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
               VALUES ($1, 'R3 Updates NonAdmin', $2, FALSE) RETURNING id"#,
        )
        .bind(&email)
        .bind(vulyk_api::auth::hash_password(&password).expect("hash"))
        .fetch_one(&pool)
        .await
        .expect("insert updates non-admin");
        vulyk_api::auth::issue_jwt(user_id, &email, false, "api-coverage-test-jwt-secret", 1)
            .expect("issue non-admin JWT")
    };
    let ghost_job = uuid::Uuid::new_v4();
    for (method, path, op, body) in [
        (
            Method::GET,
            "/api/v1/admin/updates".to_string(),
            "GET /api/v1/admin/updates",
            None,
        ),
        (
            Method::POST,
            "/api/v1/admin/updates/check".to_string(),
            "POST /api/v1/admin/updates/check",
            None,
        ),
        (
            Method::POST,
            "/api/v1/admin/updates/apply".to_string(),
            "POST /api/v1/admin/updates/apply",
            Some(serde_json::json!({ "version": "1.0.0" })),
        ),
        (
            Method::POST,
            "/api/v1/admin/updates/rollback".to_string(),
            "POST /api/v1/admin/updates/rollback",
            Some(serde_json::json!({ "confirm": "ROLLBACK" })),
        ),
        (
            Method::GET,
            "/api/v1/admin/updates/jobs".to_string(),
            "GET /api/v1/admin/updates/jobs",
            None,
        ),
        (
            Method::GET,
            format!("/api/v1/admin/updates/jobs/{ghost_job}"),
            "GET /api/v1/admin/updates/jobs/{job_id}",
            None,
        ),
        (
            Method::GET,
            "/api/v1/admin/updates/preferences".to_string(),
            "GET /api/v1/admin/updates/preferences",
            None,
        ),
        (
            Method::PUT,
            "/api/v1/admin/updates/preferences".to_string(),
            "PUT /api/v1/admin/updates/preferences",
            Some(serde_json::json!({ "check_interval_hours": 12 })),
        ),
        (
            Method::GET,
            "/api/v1/admin/updates/version-backups".to_string(),
            "GET /api/v1/admin/updates/version-backups",
            None,
        ),
        (
            Method::GET,
            "/api/v1/admin/updates/version-backups/vb-x/download".to_string(),
            "GET /api/v1/admin/updates/version-backups/{backup_id}/download",
            None,
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(json_request(method, path, &member_token, body))
            .await
            .expect("updates op as non-admin");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN, "{op}");
        credit(op, 403);
    }

    // No Compose updater sidecar in this test → ManualOnly 400s / invalid ids.
    std::env::remove_var("VULYK_UPDATER_URL");
    std::env::remove_var("VULYK_UPDATER_TOKEN");

    let apply_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/updates/apply",
            &token,
            Some(serde_json::json!({ "version": "1.2.3" })),
        ))
        .await
        .expect("apply without sidecar");
    assert_eq!(apply_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/admin/updates/apply", 400);

    let rollback_400 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/updates/rollback",
            &token,
            Some(serde_json::json!({ "confirm": "nope" })),
        ))
        .await
        .expect("rollback bad confirm");
    assert_eq!(rollback_400.status(), StatusCode::BAD_REQUEST);
    credit("POST /api/v1/admin/updates/rollback", 400);

    let job_404 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/admin/updates/jobs/{ghost_job}"),
            &token,
            None,
        ))
        .await
        .expect("missing update job");
    assert_eq!(job_404.status(), StatusCode::NOT_FOUND);
    credit("GET /api/v1/admin/updates/jobs/{job_id}", 404);

    let dl_400 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            "/api/v1/admin/updates/version-backups/not-a-vb/download",
            &token,
            None,
        ))
        .await
        .expect("download bad backup id");
    assert_eq!(dl_400.status(), StatusCode::BAD_REQUEST);
    credit(
        "GET /api/v1/admin/updates/version-backups/{backup_id}/download",
        400,
    );
}

#[tokio::test]
async fn sso_put_and_patch_aliases_have_success_and_not_found_coverage() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping SSO PUT/PATCH integration coverage: DATABASE_URL not set");
        return;
    };
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect API coverage database");
    vulyk_api::db::migrate(&pool)
        .await
        .expect("migrate API coverage database");
    let token = insert_admin_token(&pool).await;
    let provider_id: uuid::Uuid =
        sqlx::query_scalar("SELECT id FROM sso_providers WHERE provider_key = 'oidc'")
            .fetch_one(&pool)
            .await
            .expect("seeded OIDC provider");
    let app = app_router(test_state(pool, true));

    for method in [Method::PUT, Method::PATCH] {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(method.clone())
                    .uri(format!("/api/v1/admin/sso/providers/{provider_id}"))
                    .header(header::AUTHORIZATION, format!("Bearer {token}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"display_name":"Coverage OIDC"}"#))
                    .expect("SSO update request"),
            )
            .await
            .expect("SSO update response");
        assert_eq!(
            response.status(),
            StatusCode::OK,
            "{method} SSO update must succeed"
        );
        let op_key = format!("{method} /api/v1/admin/sso/providers/{{id}}");
        credit_status(&op_key, 200, "api_coverage::sso_put_patch_aliases");

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(method.clone())
                    .uri("/api/v1/admin/sso/providers/00000000-0000-4000-8000-000000000001")
                    .header(header::AUTHORIZATION, format!("Bearer {token}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"display_name":"Missing"}"#))
                    .expect("missing SSO update request"),
            )
            .await
            .expect("missing SSO update response");
        assert_eq!(
            response.status(),
            StatusCode::NOT_FOUND,
            "{method} missing SSO provider must return 404"
        );
        credit_status(&op_key, 404, "api_coverage::sso_put_patch_aliases");
    }
}

#[tokio::test]
async fn identifier_gets_return_not_found_for_random_ids() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping random-id 404 sweep: DATABASE_URL not set");
        return;
    };
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect API coverage database");
    vulyk_api::db::migrate(&pool)
        .await
        .expect("migrate API coverage database");
    let token = insert_admin_token(&pool).await;
    let (operations, manifest) = inventory();
    let app = app_router(test_state(pool, true))
        .fallback(|| async { (MISSING_ROUTE_STATUS, "API coverage missing-route sentinel") });
    let mut failures = Vec::new();

    for operation in operations.iter().filter(|operation| {
        operation.method == "GET"
            && operation.has_path_parameters
            && !manifest.public_operations.contains_key(&operation.key())
            && !manifest
                .not_found_not_applicable
                .contains_key(&operation.key())
    }) {
        let key = operation.key();
        let response = app
            .clone()
            .oneshot(request_for(operation, false, Some(&token)))
            .await
            .unwrap_or_else(|error| panic!("{key}: router request failed: {error}"));
        let status = response.status();
        if !matches!(
            status,
            StatusCode::NOT_FOUND
                | StatusCode::FORBIDDEN
                | StatusCode::BAD_REQUEST
                | StatusCode::GONE
                | StatusCode::UNAUTHORIZED
        ) {
            failures.push(format!(
                "{key}: random identifier returned {status}, expected 400/403/404/410"
            ));
        } else {
            credit_status(&key, status.as_u16(), "api_coverage::random_id_get_sweep");
        }
    }
    assert!(
        failures.is_empty(),
        "random-id error coverage failures:\n{}",
        failures.join("\n")
    );
}

#[tokio::test]
async fn ready_returns_503_when_database_unreachable() {
    let app = app_router(test_state(lazy_pool(), false));
    let response = app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/ready")
                .body(Body::empty())
                .expect("ready request"),
        )
        .await
        .expect("ready response");
    assert_eq!(
        response.status(),
        StatusCode::SERVICE_UNAVAILABLE,
        "unreachable DB must yield readiness 503"
    );
    credit_status("GET /ready", 503, "api_coverage::ready_503");
}

async fn response_text(response: axum::response::Response) -> String {
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("collect body")
        .to_bytes();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[tokio::test]
async fn sso_start_and_callback_redirect_with_mock_idp() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping SSO redirect coverage: DATABASE_URL not set");
        return;
    };
    std::env::set_var("VULYK_EGRESS_ALLOW_PRIVATE", "1");

    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect API coverage database");
    vulyk_api::db::migrate(&pool)
        .await
        .expect("migrate API coverage database");
    let token = insert_admin_token(&pool).await;
    let app = app_router(test_state(pool.clone(), true));
    let suffix = uuid::Uuid::new_v4().simple();
    let sso_email = format!("sso-cov-{suffix}@example.com");
    let sso_subject = format!("sub-{suffix}");

    // Existing user so JIT can link under registration_mode=disabled.
    let password = format!("sso-{}", uuid::Uuid::new_v4());
    sqlx::query(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, 'SSO Coverage', $2, FALSE)"#,
    )
    .bind(&sso_email)
    .bind(vulyk_api::auth::hash_password(&password).expect("hash"))
    .execute(&pool)
    .await
    .expect("insert SSO user");

    let mock_listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind SSO mock");
    let mock_addr = mock_listener.local_addr().expect("SSO mock addr");
    let mock_base = format!("http://{mock_addr}");
    let userinfo_email = sso_email.clone();
    let userinfo_subject = sso_subject.clone();
    tokio::spawn(async move {
        let mock_app = axum::Router::new()
            .route(
                "/authorize",
                axum::routing::get(|| async { "authorize ok" }),
            )
            .route(
                "/token",
                axum::routing::post(|| async {
                    axum::Json(serde_json::json!({
                        "access_token": format!("atok-{}", uuid::Uuid::new_v4()),
                        "token_type": "bearer",
                        "expires_in": 3600
                    }))
                }),
            )
            .route(
                "/userinfo",
                axum::routing::get(move || {
                    let email = userinfo_email.clone();
                    let subject = userinfo_subject.clone();
                    async move {
                        axum::Json(serde_json::json!({
                            "sub": subject,
                            "email": email,
                            "email_verified": true,
                            "name": "SSO Coverage"
                        }))
                    }
                }),
            );
        axum::serve(mock_listener, mock_app)
            .await
            .expect("serve SSO mock");
    });
    tokio::time::sleep(Duration::from_millis(30)).await;

    let provider_id: uuid::Uuid =
        sqlx::query_scalar("SELECT id FROM sso_providers WHERE provider_key = 'oidc'")
            .fetch_one(&pool)
            .await
            .expect("seeded OIDC provider");
    let client_id = format!("cov-client-{}", uuid::Uuid::new_v4());
    let client_secret = format!("cov-secret-{}", uuid::Uuid::new_v4());
    let configure = app
        .clone()
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/admin/sso/providers/{provider_id}"),
            &token,
            Some(serde_json::json!({
                "enabled": true,
                "client_id": client_id,
                "client_secret": client_secret,
                "authorization_endpoint": format!("{mock_base}/authorize"),
                "token_endpoint": format!("{mock_base}/token"),
                "userinfo_endpoint": format!("{mock_base}/userinfo"),
                "issuer_url": mock_base,
                "scopes": "openid email profile"
            })),
        ))
        .await
        .expect("configure SSO provider");
    let configure_status = configure.status();
    if configure_status != StatusCode::OK {
        panic!("configure SSO: {}", response_text(configure).await);
    }

    let start = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/v1/auth/sso/oidc/start?redirect_to=%2Fprojects")
                .body(Body::empty())
                .expect("SSO start request"),
        )
        .await
        .expect("SSO start response");
    assert_eq!(
        start.status(),
        StatusCode::TEMPORARY_REDIRECT,
        "SSO start must redirect with 307"
    );
    credit_status(
        "GET /api/v1/auth/sso/{key}/start",
        307,
        "api_coverage::sso_mock_idp",
    );
    let location = start
        .headers()
        .get(header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .expect("SSO start Location")
        .to_string();
    assert!(
        location.starts_with(&format!("{mock_base}/authorize")),
        "authorize URL should target mock IdP: {location}"
    );
    // URL-safe base64 state is not percent-encoded by urlencoding for these chars.
    let state = location
        .split(['?', '&'])
        .find_map(|part| part.strip_prefix("state="))
        .expect("state in authorize URL")
        .to_string();

    let callback = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!(
                    "/api/v1/auth/sso/callback?code={}&state={}",
                    uuid::Uuid::new_v4(),
                    urlencoding::encode(&state)
                ))
                .body(Body::empty())
                .expect("SSO callback request"),
        )
        .await
        .expect("SSO callback response");
    let callback_status = callback.status();
    if callback_status != StatusCode::TEMPORARY_REDIRECT {
        panic!(
            "SSO callback must redirect with 307: {}",
            response_text(callback).await
        );
    }
    credit_status(
        "GET /api/v1/auth/sso/callback",
        307,
        "api_coverage::sso_mock_idp",
    );

    // Disable provider again so other suites are not surprised.
    let _ = app
        .oneshot(json_request(
            Method::PUT,
            format!("/api/v1/admin/sso/providers/{provider_id}"),
            &token,
            Some(serde_json::json!({
                "enabled": false,
                "client_id": "",
                "client_secret": ""
            })),
        ))
        .await;
}

#[tokio::test]
async fn saml_metadata_and_acs_validation() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping SAML coverage: DATABASE_URL not set");
        return;
    };

    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect API coverage database");
    vulyk_api::db::migrate(&pool)
        .await
        .expect("migrate API coverage database");
    let app = app_router(test_state(pool.clone(), true));

    // Seeded saml row with empty client_id → 400.
    let meta_bad = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/v1/auth/sso/saml/metadata")
                .body(Body::empty())
                .expect("metadata request"),
        )
        .await
        .expect("metadata response");
    assert_eq!(
        meta_bad.status(),
        StatusCode::BAD_REQUEST,
        "SAML metadata unconfigured: {}",
        response_text(meta_bad).await
    );
    credit_status(
        "GET /api/v1/auth/sso/saml/metadata",
        400,
        "api_coverage::saml_metadata_unconfigured",
    );

    sqlx::query(
        r#"UPDATE sso_providers
           SET client_id = 'urn:vulyk:sp:coverage',
               enabled = TRUE,
               updated_at = NOW()
           WHERE provider_key = 'saml'"#,
    )
    .execute(&pool)
    .await
    .expect("configure saml client_id");

    let metadata = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/v1/auth/sso/saml/metadata")
                .body(Body::empty())
                .expect("metadata request"),
        )
        .await
        .expect("metadata response");
    assert_eq!(
        metadata.status(),
        StatusCode::OK,
        "SAML metadata: {}",
        response_text(metadata).await
    );
    credit_status(
        "GET /api/v1/auth/sso/saml/metadata",
        200,
        "api_coverage::saml_metadata",
    );

    // Temporarily remove the seeded row to credit 404, then restore.
    sqlx::query("DELETE FROM sso_providers WHERE provider_key = 'saml'")
        .execute(&pool)
        .await
        .expect("delete saml provider");
    let meta_missing = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/v1/auth/sso/saml/metadata")
                .body(Body::empty())
                .expect("metadata 404 request"),
        )
        .await
        .expect("metadata 404 response");
    assert_eq!(
        meta_missing.status(),
        StatusCode::NOT_FOUND,
        "SAML metadata missing provider: {}",
        response_text(meta_missing).await
    );
    credit_status(
        "GET /api/v1/auth/sso/saml/metadata",
        404,
        "api_coverage::saml_metadata_missing",
    );
    sqlx::query(
        r#"INSERT INTO sso_providers (
               provider_key, display_name, issuer_url, authorization_endpoint,
               scopes, extra_config, client_id, enabled
           ) VALUES (
               'saml', 'SAML 2.0', NULL, NULL, 'saml', '{}'::jsonb,
               'urn:vulyk:sp:coverage', TRUE
           )
           ON CONFLICT (provider_key) DO NOTHING"#,
    )
    .execute(&pool)
    .await
    .expect("restore saml provider");

    let acs_missing = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/sso/saml/acs")
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from("SAMLResponse=&RelayState=only-relay"))
                .expect("acs missing response"),
        )
        .await
        .expect("acs missing");
    assert_eq!(
        acs_missing.status(),
        StatusCode::BAD_REQUEST,
        "ACS empty SAMLResponse: {}",
        response_text(acs_missing).await
    );
    credit_status(
        "POST /api/v1/auth/sso/saml/acs",
        400,
        "api_coverage::saml_acs_missing_response",
    );

    sqlx::query(
        r#"UPDATE sso_providers SET enabled = FALSE, updated_at = NOW()
           WHERE provider_key = 'saml'"#,
    )
    .execute(&pool)
    .await
    .expect("disable saml");

    let acs_disabled = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/sso/saml/acs")
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(
                    "SAMLResponse=abc&RelayState=missing-oauth-state",
                ))
                .expect("acs disabled request"),
        )
        .await
        .expect("acs disabled");
    assert_eq!(
        acs_disabled.status(),
        StatusCode::FORBIDDEN,
        "ACS disabled provider: {}",
        response_text(acs_disabled).await
    );
    credit_status(
        "POST /api/v1/auth/sso/saml/acs",
        403,
        "api_coverage::saml_acs_disabled",
    );

    sqlx::query(
        r#"UPDATE sso_providers
           SET enabled = TRUE,
               client_id = 'urn:vulyk:sp:coverage',
               issuer_url = 'https://idp.example.com/saml',
               authorization_endpoint = 'https://idp.example.com/sso',
               extra_config = $1::jsonb,
               updated_at = NOW()
           WHERE provider_key = 'saml'"#,
    )
    .bind(
        serde_json::json!({
            "idp_x509_certificate": vulyk_api::saml::FIXTURE_IDP_CERT_PEM,
            "trust_email_attributes": true
        })
        .to_string(),
    )
    .execute(&pool)
    .await
    .expect("configure saml IdP");

    let acs = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/sso/saml/acs")
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(
                    "SAMLResponse=abc&RelayState=missing-oauth-state",
                ))
                .expect("acs request"),
        )
        .await
        .expect("acs response");
    assert_eq!(
        acs.status(),
        StatusCode::UNAUTHORIZED,
        "ACS without login state: {}",
        response_text(acs).await
    );
    credit_status(
        "POST /api/v1/auth/sso/saml/acs",
        401,
        "api_coverage::saml_acs_no_state",
    );

    let suffix = uuid::Uuid::new_v4().simple();
    let sso_email = format!("saml-cov-{suffix}@example.com");
    let password = format!("saml-{}", uuid::Uuid::new_v4());
    sqlx::query(
        r#"INSERT INTO users (email, display_name, password_hash, is_system_admin)
           VALUES ($1, 'SAML Coverage', $2, FALSE)"#,
    )
    .bind(&sso_email)
    .bind(vulyk_api::auth::hash_password(&password).expect("hash"))
    .execute(&pool)
    .await
    .expect("insert SAML link user");

    let start = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/v1/auth/sso/saml/start?redirect_to=%2Fprojects")
                .body(Body::empty())
                .expect("saml start request"),
        )
        .await
        .expect("saml start");
    let start_status = start.status();
    let authorize_url = start
        .headers()
        .get(header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    if start_status != StatusCode::TEMPORARY_REDIRECT || authorize_url.is_none() {
        panic!(
            "SAML start: status={start_status} body={}",
            response_text(start).await
        );
    }
    let authorize_url = authorize_url.expect("SAML start Location");

    let provider = vulyk_api::sso::load_provider_by_key(&pool, "saml")
        .await
        .expect("load saml")
        .expect("saml provider row");
    let base = "http://localhost:8080";
    let (saml_response, relay_state) =
        vulyk_api::saml::fixture_signed_acs_post(&provider, base, &authorize_url, &sso_email)
            .expect("signed ACS fixture");
    let relay = relay_state.expect("relay state from start");
    let body = format!(
        "SAMLResponse={}&RelayState={}",
        urlencoding::encode(&saml_response),
        urlencoding::encode(&relay)
    );
    let acs_ok = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/sso/saml/acs")
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(body))
                .expect("acs success request"),
        )
        .await
        .expect("acs success");
    assert_eq!(
        acs_ok.status(),
        StatusCode::TEMPORARY_REDIRECT,
        "ACS success: {}",
        response_text(acs_ok).await
    );
    credit_status(
        "POST /api/v1/auth/sso/saml/acs",
        307,
        "api_coverage::saml_acs_success",
    );
}

#[tokio::test]
async fn admin_updates_apply_rollback_download_with_mock_sidecar() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping updater sidecar coverage: DATABASE_URL not set");
        return;
    };

    // Process-wide env; serialize with other updater-sensitive work in this binary.
    static UPDATER_ENV_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _guard = UPDATER_ENV_LOCK.lock().await;

    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect API coverage database");
    vulyk_api::db::migrate(&pool)
        .await
        .expect("migrate API coverage database");
    let token = insert_admin_token(&pool).await;
    let app = app_router(test_state(pool.clone(), true));

    let _ = sqlx::query(
        "UPDATE update_jobs SET status = 'failed', finished_at = NOW(), updated_at = NOW() \
         WHERE status IN ('pending', 'running')",
    )
    .execute(&pool)
    .await;

    let mock_listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind updater mock");
    let mock_addr = mock_listener.local_addr().expect("updater mock addr");
    let mock_base = format!("http://{mock_addr}");
    let updater_token = format!("upd-token-{}", uuid::Uuid::new_v4());
    let expected_token = updater_token.clone();
    tokio::spawn(async move {
        use axum::response::IntoResponse;

        async fn upgrade(
            headers: axum::http::HeaderMap,
            axum::extract::State(expected): axum::extract::State<String>,
        ) -> axum::response::Response {
            let got = headers
                .get("X-Vulyk-Updater-Token")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("");
            if got != expected {
                return (
                    StatusCode::UNAUTHORIZED,
                    axum::Json(serde_json::json!({"error": "bad token"})),
                )
                    .into_response();
            }
            (
                StatusCode::OK,
                axum::Json(serde_json::json!({
                    "job_id": uuid::Uuid::new_v4().to_string()
                })),
            )
                .into_response()
        }
        async fn rollback(
            headers: axum::http::HeaderMap,
            axum::extract::State(expected): axum::extract::State<String>,
        ) -> axum::response::Response {
            let got = headers
                .get("X-Vulyk-Updater-Token")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("");
            if got != expected {
                return (StatusCode::UNAUTHORIZED, "bad token").into_response();
            }
            (
                StatusCode::OK,
                axum::Json(serde_json::json!({
                    "job_id": uuid::Uuid::new_v4().to_string()
                })),
            )
                .into_response()
        }
        async fn job_status() -> axum::Json<serde_json::Value> {
            axum::Json(serde_json::json!({
                "status": "succeeded",
                "progress": 100,
                "message": "done",
                "log": "ok"
            }))
        }
        async fn download_backup(
            axum::extract::Path(backup_id): axum::extract::Path<String>,
        ) -> axum::response::Response {
            if backup_id == "vb-missing" {
                return StatusCode::NOT_FOUND.into_response();
            }
            (
                StatusCode::OK,
                [(
                    header::CONTENT_TYPE,
                    axum::http::HeaderValue::from_static("application/gzip"),
                )],
                vec![0x1fu8, 0x8b, 0x08, 0x00],
            )
                .into_response()
        }
        let mock_app = axum::Router::new()
            .route("/v1/upgrade", axum::routing::post(upgrade))
            .route("/v1/rollback", axum::routing::post(rollback))
            .route("/v1/jobs/{id}", axum::routing::get(job_status))
            .route(
                "/v1/version-backups/{backup_id}/download",
                axum::routing::get(download_backup),
            )
            .with_state(expected_token);
        axum::serve(mock_listener, mock_app)
            .await
            .expect("serve updater mock");
    });
    tokio::time::sleep(Duration::from_millis(30)).await;

    std::env::set_var("VULYK_UPDATER_URL", &mock_base);
    std::env::set_var("VULYK_UPDATER_TOKEN", &updater_token);

    let apply = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/updates/apply",
            &token,
            Some(serde_json::json!({ "version": "9.9.9" })),
        ))
        .await
        .expect("apply update");
    let apply_status = apply.status();
    if apply_status != StatusCode::ACCEPTED {
        panic!("apply with sidecar: {}", response_text(apply).await);
    }
    credit_status(
        "POST /api/v1/admin/updates/apply",
        202,
        "api_coverage::updater_sidecar",
    );

    let apply_409 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/updates/apply",
            &token,
            Some(serde_json::json!({ "version": "9.9.9" })),
        ))
        .await
        .expect("apply while job active");
    assert_eq!(apply_409.status(), StatusCode::CONFLICT);
    credit_status(
        "POST /api/v1/admin/updates/apply",
        409,
        "api_coverage::updater_sidecar",
    );

    let _ = sqlx::query(
        "UPDATE update_jobs SET status = 'succeeded', finished_at = NOW(), updated_at = NOW() \
         WHERE status IN ('pending', 'running')",
    )
    .execute(&pool)
    .await;

    let rollback = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/updates/rollback",
            &token,
            Some(serde_json::json!({
                "confirm": "ROLLBACK",
                "version": "9.9.8"
            })),
        ))
        .await
        .expect("rollback update");
    let rollback_status = rollback.status();
    if rollback_status != StatusCode::ACCEPTED {
        panic!("rollback with sidecar: {}", response_text(rollback).await);
    }
    credit_status(
        "POST /api/v1/admin/updates/rollback",
        202,
        "api_coverage::updater_sidecar",
    );

    let rollback_409 = app
        .clone()
        .oneshot(json_request(
            Method::POST,
            "/api/v1/admin/updates/rollback",
            &token,
            Some(serde_json::json!({
                "confirm": "ROLLBACK",
                "version": "9.9.8"
            })),
        ))
        .await
        .expect("rollback while job active");
    assert_eq!(rollback_409.status(), StatusCode::CONFLICT);
    credit_status(
        "POST /api/v1/admin/updates/rollback",
        409,
        "api_coverage::updater_sidecar",
    );

    let backup_id = format!("vb-{}", uuid::Uuid::new_v4().simple());
    let download = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            format!("/api/v1/admin/updates/version-backups/{backup_id}/download"),
            &token,
            None,
        ))
        .await
        .expect("download backup");
    let download_status = download.status();
    if download_status != StatusCode::OK {
        panic!("backup download: {}", response_text(download).await);
    }
    credit_status(
        "GET /api/v1/admin/updates/version-backups/{backup_id}/download",
        200,
        "api_coverage::updater_sidecar",
    );

    let download_404 = app
        .clone()
        .oneshot(json_request(
            Method::GET,
            "/api/v1/admin/updates/version-backups/vb-missing/download",
            &token,
            None,
        ))
        .await
        .expect("download missing backup");
    assert_eq!(download_404.status(), StatusCode::NOT_FOUND);
    credit_status(
        "GET /api/v1/admin/updates/version-backups/{backup_id}/download",
        404,
        "api_coverage::updater_sidecar",
    );

    std::env::remove_var("VULYK_UPDATER_URL");
    std::env::remove_var("VULYK_UPDATER_TOKEN");
}
