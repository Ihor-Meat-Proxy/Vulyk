//! #427: large ingest bodies must respect MAX_UPLOAD_BYTES and store by
//! reference in `job_payload_blobs` instead of inlining into `jobs.payload`.

use std::time::{Duration, Instant};

use serde_json::{json, Value};
use uuid::Uuid;

use vulyk_api::limits::MAX_UPLOAD_BYTES;
use vulyk_api::services::job_blobs::{self, INLINE_JOB_CONTENT_MAX};

async fn connect_pool() -> sqlx::PgPool {
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set for integration tests");
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect db");
    vulyk_api::db::migrate(&pool).await.expect("migrate");
    pool
}

async fn spawn_app(pool: sqlx::PgPool) -> String {
    let state = vulyk_api::routes::AppState {
        pool,
        secrets: vulyk_api::crypto::SecretsKey::parse("test-secrets-key"),
        auth: vulyk_api::auth::AuthConfig {
            required: false,
            jwt_secret: "test-secret".into(),
            jwt_ttl_hours: 12,
            session_ttl_hours: 168,
        },
        login_throttle: vulyk_api::auth::LoginThrottle::new(),
        password_policy: vulyk_api::auth::PasswordPolicy::from_env(),
    };
    let app = vulyk_api::routes::app_router(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve");
    });
    tokio::time::sleep(Duration::from_millis(50)).await;
    format!("http://{addr}")
}

async fn seed_project_run(pool: &sqlx::PgPool) -> (Uuid, Uuid) {
    let key = format!(
        "P{}",
        Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    );
    let project_id: Uuid = sqlx::query_scalar(
        r#"INSERT INTO projects (key, name, case_key_prefix, next_case_number)
           VALUES ($1, $2, $3, 1)
           RETURNING id"#,
    )
    .bind(&key)
    .bind("Payload by-ref")
    .bind(&key)
    .fetch_one(pool)
    .await
    .expect("insert project");

    let seq: i32 = sqlx::query_scalar(
        r#"UPDATE projects SET next_run_number = next_run_number + 1
           WHERE id = $1 RETURNING next_run_number"#,
    )
    .bind(project_id)
    .fetch_one(pool)
    .await
    .expect("run seq");
    let display_id = format!("{key}-R-{seq}");
    let slug = format!("{key}-R-ci-{seq}-20260101T000000Z");
    let run_id: Uuid = sqlx::query_scalar(
        r#"INSERT INTO test_runs (
             project_id, name, source, status, lifecycle,
             display_id, slug, seq_number
           ) VALUES ($1, 'by-ref-run', 'ci', 'open', 'ci', $2, $3, $4)
           RETURNING id"#,
    )
    .bind(project_id)
    .bind(&display_id)
    .bind(&slug)
    .bind(seq)
    .fetch_one(pool)
    .await
    .expect("insert run");

    (project_id, run_id)
}

/// Oversized content string is rejected before enqueue (content-level guard).
#[tokio::test]
async fn ingest_rejects_content_over_max_upload_bytes() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let pool = connect_pool().await;
    let (project_id, run_id) = seed_project_run(&pool).await;
    let err = job_blobs::ingest_job_payload(
        &pool,
        run_id,
        project_id,
        "junit",
        "x".repeat(MAX_UPLOAD_BYTES + 1),
        "junit",
        true,
        false,
    )
    .await
    .expect_err("oversized content must fail");
    assert!(
        matches!(err, vulyk_api::error::AppError::PayloadTooLarge(_)),
        "expected PayloadTooLarge, got {err:?}"
    );
}

/// Large (but allowed) bodies go to `job_payload_blobs`; `jobs.payload` stays small.
#[tokio::test]
async fn large_ingest_job_stores_content_by_reference() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let pool = connect_pool().await;
    let (project_id, run_id) = seed_project_run(&pool).await;

    // Just over the inline threshold: must offload to a blob row.
    let body_len = INLINE_JOB_CONTENT_MAX + 8 * 1024;
    let content = format!(
        r#"<?xml version="1.0"?><testsuite name="big" tests="1"><testcase classname="t" name="ok" time="0.01"/><!--{}--></testsuite>"#,
        "y".repeat(body_len)
    );
    assert!(
        content.len() > INLINE_JOB_CONTENT_MAX,
        "fixture must exceed inline max"
    );
    assert!(
        content.len() <= MAX_UPLOAD_BYTES,
        "fixture must stay under upload max"
    );

    let started = Instant::now();
    let payload = job_blobs::ingest_job_payload(
        &pool,
        run_id,
        project_id,
        "junit",
        content.clone(),
        "junit",
        true,
        false,
    )
    .await
    .expect("build payload");
    let build_ms = started.elapsed().as_millis();

    assert!(
        payload.get("content").is_none(),
        "large body must not be inlined in jobs.payload JSON; got keys {:?}",
        payload.as_object().map(|o| o.keys().collect::<Vec<_>>())
    );
    let blob_id = payload
        .get("content_blob_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
        .expect("content_blob_id");

    let stored: String = sqlx::query_scalar("SELECT content FROM job_payload_blobs WHERE id = $1")
        .bind(blob_id)
        .fetch_one(&pool)
        .await
        .expect("blob row");
    assert_eq!(stored.len(), content.len());

    let job = vulyk_api::services::jobs::enqueue(&pool, "ingest_junit", payload, 5)
        .await
        .expect("enqueue");
    let payload_bytes: i64 =
        sqlx::query_scalar("SELECT pg_column_size(payload)::bigint FROM jobs WHERE id = $1")
            .bind(job.id)
            .fetch_one(&pool)
            .await
            .expect("payload size");
    assert!(
        (payload_bytes as usize) < INLINE_JOB_CONTENT_MAX,
        "jobs.payload must stay under inline max after offload; got {payload_bytes} bytes for {}-byte body",
        content.len()
    );

    // Worker must resolve the blob and complete the job. Shared CI DBs may have
    // other pending jobs ahead of ours, so drain until this job is terminal.
    let secrets = vulyk_api::crypto::SecretsKey::parse("test-secrets-key");
    let worker = format!("byref-{}", Uuid::new_v4());
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut status = String::new();
    while Instant::now() < deadline {
        status = sqlx::query_scalar("SELECT status FROM jobs WHERE id = $1")
            .bind(job.id)
            .fetch_one(&pool)
            .await
            .expect("job status");
        if status == "completed" || status == "failed" {
            break;
        }
        let _ = vulyk_api::jobs::process_one(&pool, &secrets, &worker)
            .await
            .expect("process_one");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let last_error: Option<String> =
        sqlx::query_scalar("SELECT last_error FROM jobs WHERE id = $1")
            .bind(job.id)
            .fetch_one(&pool)
            .await
            .expect("last_error");
    assert_eq!(
        status, "completed",
        "ingest with blob content must complete (last_error={last_error:?})"
    );

    let blob_gone: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM job_payload_blobs WHERE id = $1")
            .bind(blob_id)
            .fetch_optional(&pool)
            .await
            .expect("blob lookup");
    assert!(
        blob_gone.is_none(),
        "blob must be deleted after successful job"
    );

    eprintln!(
        "by-ref ingest: content_bytes={} jobs.payload_bytes={} build_ms={}",
        content.len(),
        payload_bytes,
        build_ms
    );
}

/// HTTP ingest accepts bodies above Axum's 2 MiB default (aligned with MAX_UPLOAD_BYTES).
#[tokio::test]
async fn http_ingest_accepts_body_above_axum_default_2mib() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let pool = connect_pool().await;
    let base = spawn_app(pool.clone()).await;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .unwrap();

    let key = format!(
        "H{}",
        Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    );
    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&json!({ "key": key, "name": "HTTP limit" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let project_id = project["id"].as_str().unwrap();
    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&json!({ "name": "http-big", "source": "ci" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let run_id = run
        .get("id")
        .or_else(|| run.get("run").and_then(|r| r.get("id")))
        .and_then(|v| v.as_str())
        .unwrap();

    // ~2.5 MiB content — rejected by Axum's default 2 MiB limit before this fix.
    let pad = "z".repeat(2 * 1024 * 1024 + 512 * 1024);
    let content = format!(
        r#"<?xml version="1.0"?><testsuite name="big" tests="1"><testcase classname="t" name="ok" time="0.01"/><!--{pad}--></testsuite>"#
    );
    assert!(content.len() > 2 * 1024 * 1024);

    let started = Instant::now();
    let resp = client
        .post(format!("{base}/api/v1/runs/{run_id}/ingest"))
        .json(&json!({
            "format": "junit",
            "content": content,
            "source": "junit",
            "async_mode": true,
        }))
        .send()
        .await
        .expect("http ingest");
    let status = resp.status();
    let body: Value = resp.json().await.unwrap_or_else(|_| json!({}));
    assert!(
        status.is_success(),
        "expected 2xx for ~2.5MiB ingest (Axum default is 2MiB); got {status} body={body}"
    );
    assert!(
        body.get("job_id").and_then(|v| v.as_str()).is_some(),
        "async ingest should return job_id; body={body}"
    );
    eprintln!(
        "http ingest above 2MiB: content_bytes={} elapsed_ms={} status={}",
        content.len(),
        started.elapsed().as_millis(),
        status
    );
}
