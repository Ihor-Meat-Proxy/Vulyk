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
                "key": format!("CV{}", &suffix.to_string()[..6].to_uppercase())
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
                "key": format!("CR{}", &suffix.to_string()[..6].to_uppercase())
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
