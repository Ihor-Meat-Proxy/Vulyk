//! #320: failure categories + signature clustering.

use std::time::Duration;

use serde_json::Value;

async fn spawn_app() -> String {
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set for integration tests");
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect db");
    vulyk_api::db::migrate(&pool).await.expect("migrate");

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

async fn create_project(client: &reqwest::Client, base: &str) -> String {
    let key = format!(
        "C{}",
        uuid::Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    );
    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&serde_json::json!({ "key": key, "name": "Categories" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    project["id"].as_str().unwrap().to_string()
}

async fn create_case(
    client: &reqwest::Client,
    base: &str,
    project_id: &str,
    title: &str,
) -> String {
    let case: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/cases"))
        .json(&serde_json::json!({
            "title": title,
            "steps": [{ "action": "Do", "expected_result": "ok" }]
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    case["case"]["id"].as_str().unwrap().to_string()
}

async fn post_run_results(
    client: &reqwest::Client,
    base: &str,
    project_id: &str,
    name: &str,
    results: Value,
) -> String {
    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&serde_json::json!({
            "name": name,
            "source": "api",
            "status": "completed"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let run_id = run["run"]["id"].as_str().unwrap().to_string();
    client
        .post(format!("{base}/api/v1/runs/{run_id}/results:bulk"))
        .json(&serde_json::json!({ "results": results }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    run_id
}

#[tokio::test]
async fn categories_and_clusters_classify_and_group() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let base = spawn_app().await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base).await;
    let c_timeout = create_case(&client, &base, &project_id, "timeout").await;
    let c_assert = create_case(&client, &base, &project_id, "assert").await;
    let c_infra = create_case(&client, &base, &project_id, "infra").await;
    let c_same_a = create_case(&client, &base, &project_id, "same-a").await;
    let c_same_b = create_case(&client, &base, &project_id, "same-b").await;
    let c_pass = create_case(&client, &base, &project_id, "pass").await;

    let run_id = post_run_results(
        &client,
        &base,
        &project_id,
        "cat-run",
        serde_json::json!([
            { "case_id": c_timeout, "status": "Failed", "message": "Error: Timeout 5000ms exceeded" },
            { "case_id": c_assert, "status": "Failed", "message": "Expected true toEqual false" },
            { "case_id": c_infra, "status": "Broken", "message": "connect ECONNREFUSED 127.0.0.1:5432" },
            { "case_id": c_same_a, "status": "Failed",
              "message": "NullPointer at 550e8400-e29b-41d4-a716-446655440000 on 2026-12-01T10:00:00Z" },
            { "case_id": c_same_b, "status": "Failed",
              "message": "NullPointer at 11111111-1111-1111-1111-111111111111 on 2026-11-01T09:00:00Z" },
            { "case_id": c_pass, "status": "Passed", "message": "ok" }
        ]),
    )
    .await;

    let rules: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/category-rules"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(rules["using_builtin"], true);
    assert!(rules["rules"].as_array().unwrap().len() >= 4);

    let cats: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/categories?run_id={run_id}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();

    let names: Vec<&str> = cats["categories"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"Timeout"), "{names:?}");
    assert!(names.contains(&"Assertion"), "{names:?}");
    assert!(names.contains(&"Infrastructure"), "{names:?}");
    assert!(names.contains(&"Product defects"), "{names:?}");
    // Passed results are not categorised.
    let total: i64 = cats["categories"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["counts"]["total"].as_i64().unwrap_or(0))
        .sum();
    assert_eq!(total, 5, "pass excluded: {cats}");

    let clusters: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/clusters?run_id={run_id}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let twin = clusters["clusters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["size"].as_i64() == Some(2))
        .expect("uuid/ts twin cluster");
    assert!(twin["sample_message"]
        .as_str()
        .unwrap()
        .contains("NullPointer"));

    // #525: run-report group_by=error_signature reuses the same normalisation.
    let groups: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/runs/{run_id}/groups?group_by=error_signature"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(groups["group_by"], "error_signature");
    let sig_groups = groups["groups"].as_array().unwrap();
    let twin_group = sig_groups
        .iter()
        .find(|g| g["counts"]["total"].as_i64() == Some(2))
        .expect("uuid/ts twin signature group");
    assert!(twin_group["label"]
        .as_str()
        .unwrap()
        .contains("NullPointer"));
    assert_eq!(twin_group["members"].as_array().unwrap().len(), 2);
    assert!(twin_group["signature"]
        .as_str()
        .unwrap()
        .contains("nullpointer"));
    assert!(
        sig_groups
            .iter()
            .any(|g| g["counts"]["total"].as_i64() == Some(1)),
        "distinct failures stay separate: {groups}"
    );

    // Custom rule shadows Assertion into a named bucket.
    let put: Value = client
        .put(format!(
            "{base}/api/v1/projects/{project_id}/reports/category-rules"
        ))
        .json(&serde_json::json!({
            "rules": [{
                "name": "CustomAssert",
                "matchedStatuses": ["Failed"],
                "messageRegex": "(?is).*Expected.*",
                "flaky": null
            }]
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(put["using_builtin"], false);

    let cats2: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/categories?run_id={run_id}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let names2: Vec<&str> = cats2["categories"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert!(names2.contains(&"CustomAssert"), "{names2:?}");

    let bad = client
        .put(format!(
            "{base}/api/v1/projects/{project_id}/reports/category-rules"
        ))
        .json(&serde_json::json!({
            "rules": [{ "name": "Bad", "messageRegex": "(unterminated" }]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status(), reqwest::StatusCode::BAD_REQUEST);

    // #525: bulk classify by signature overrides both twin NullPointer results.
    let twin_sig = twin["signature"].as_str().unwrap();
    let classify: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/reports/runs/{run_id}/classify-by-signature"
        ))
        .json(&serde_json::json!({
            "signature": twin_sig,
            "category": "Known flake"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(classify["matched"].as_i64(), Some(2));
    assert_eq!(classify["updated"].as_i64(), Some(2));

    let cats3: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/reports/categories?run_id={run_id}"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let names3: Vec<&str> = cats3["categories"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert!(names3.contains(&"Known flake"), "{names3:?}");
    let known = cats3["categories"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "Known flake")
        .unwrap();
    assert_eq!(known["counts"]["total"].as_i64(), Some(2));

    let bad_classify = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/reports/runs/{run_id}/classify-by-signature"
        ))
        .json(&serde_json::json!({
            "signature": "",
            "category": "x"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(bad_classify.status(), reqwest::StatusCode::BAD_REQUEST);
}
