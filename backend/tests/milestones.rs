//! Milestones / releases (#241): CRUD, linking, report, delete nulls FKs.

use std::time::Duration;

use reqwest::StatusCode;
use serde_json::{json, Value};
use uuid::Uuid;

async fn spawn_app(auth_required: bool) -> (String, sqlx::PgPool) {
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set for integration tests");
    let pool = vulyk_api::db::connect(&database_url)
        .await
        .expect("connect db");
    vulyk_api::db::migrate(&pool).await.expect("migrate");

    let state = vulyk_api::routes::AppState {
        pool: pool.clone(),
        secrets: vulyk_api::crypto::SecretsKey::parse("test-secrets-key"),
        auth: vulyk_api::auth::AuthConfig {
            required: auth_required,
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
    (format!("http://{addr}"), pool)
}

fn uniq(prefix: &str) -> String {
    format!(
        "{prefix}{}",
        Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    )
}

async fn create_project(client: &reqwest::Client, base: &str, name: &str) -> String {
    let project: Value = client
        .post(format!("{base}/api/v1/projects"))
        .json(&json!({ "key": uniq("MS"), "name": name }))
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

#[tokio::test]
async fn milestone_crud_link_report_and_delete_nulls() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, _pool) = spawn_app(false).await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base, "Milestones").await;

    let created: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/milestones"))
        .json(&json!({
            "name": "0.8.0",
            "description": "Quality milestone",
            "kind": "milestone",
            "status": "open",
            "end_date": "2027-02-14"
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let milestone_id = created["id"].as_str().unwrap().to_string();
    assert_eq!(created["name"], "0.8.0");
    assert_eq!(created["kind"], "milestone");
    assert_eq!(created["status"], "open");

    let dup = client
        .post(format!("{base}/api/v1/projects/{project_id}/milestones"))
        .json(&json!({ "name": "0.8.0" }))
        .send()
        .await
        .unwrap();
    assert_eq!(dup.status(), StatusCode::CONFLICT);

    let bad_kind = client
        .post(format!("{base}/api/v1/projects/{project_id}/milestones"))
        .json(&json!({ "name": "Bad", "kind": "epic" }))
        .send()
        .await
        .unwrap();
    assert_eq!(bad_kind.status(), StatusCode::BAD_REQUEST);

    let plan: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/plans"))
        .json(&json!({
            "name": "Smoke plan",
            "milestone_id": milestone_id
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(plan["plan"]["milestone_id"], milestone_id);

    let campaign: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/campaigns"))
        .json(&json!({
            "name": "Release campaign",
            "milestone_id": milestone_id
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(campaign["milestone_id"], milestone_id);

    let run: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&json!({
            "name": "Milestone run",
            "milestone_id": milestone_id,
            "include_all_cases": true
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(run["run"]["milestone_id"], milestone_id);

    let report: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/milestones/{milestone_id}/report"
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(report["plan_count"], 1);
    assert_eq!(report["campaign_count"], 1);
    assert_eq!(report["run_count"], 1);
    assert_eq!(report["milestone"]["name"], "0.8.0");

    let updated: Value = client
        .put(format!(
            "{base}/api/v1/projects/{project_id}/milestones/{milestone_id}"
        ))
        .json(&json!({ "status": "closed", "kind": "release" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(updated["status"], "closed");
    assert_eq!(updated["kind"], "release");

    let del = client
        .delete(format!(
            "{base}/api/v1/projects/{project_id}/milestones/{milestone_id}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(del.status(), StatusCode::NO_CONTENT);

    let plan_after: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/plans/{}",
            plan["plan"]["id"].as_str().unwrap()
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(plan_after["plan"]["milestone_id"].is_null());

    let campaign_after: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/campaigns/{}",
            campaign["id"].as_str().unwrap()
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(campaign_after["milestone_id"].is_null());

    let run_after: Value = client
        .get(format!(
            "{base}/api/v1/projects/{project_id}/runs/{}",
            run["run"]["id"].as_str().unwrap()
        ))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(run_after["run"]["milestone_id"].is_null());
}

#[tokio::test]
async fn effective_milestone_sources_and_conflict() {
    if std::env::var("DATABASE_URL").is_err() {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    }
    let (base, pool) = spawn_app(false).await;
    let client = reqwest::Client::new();
    let project_id = create_project(&client, &base, "Effective MS").await;
    let project_uuid = Uuid::parse_str(&project_id).unwrap();

    let ms_a: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/milestones"))
        .json(&json!({ "name": "A", "kind": "milestone", "status": "open" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let ms_b: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/milestones"))
        .json(&json!({ "name": "B", "kind": "milestone", "status": "open" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let a = ms_a["id"].as_str().unwrap();
    let b = ms_b["id"].as_str().unwrap();

    // Plan-scoped runs need at least one project case (include_all fills after empty plan match).
    let _case: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/cases"))
        .json(&json!({ "title": "Effective MS case", "status": "ready" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();

    // Run-explicit only → source=run
    let run_explicit: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&json!({
            "name": "Explicit only",
            "milestone_id": a,
            "include_all_cases": true
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(run_explicit["effective_milestone"]["source"], "run");
    assert_eq!(run_explicit["effective_milestone"]["id"], a);
    assert_eq!(run_explicit["milestone_conflict"], false);

    // Plan-only → source=plan
    let plan: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/plans"))
        .json(&json!({ "name": "Plan A", "milestone_id": a }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let plan_id = plan["plan"]["id"].as_str().unwrap();
    let run_plan: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&json!({
            "name": "From plan",
            "plan_id": plan_id,
            "include_all_cases": true
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(run_plan["effective_milestone"]["source"], "plan");
    assert_eq!(run_plan["effective_milestone"]["id"], a);

    // Agreeing explicit + plan → ok, effective still plan
    let run_agree: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&json!({
            "name": "Agree",
            "plan_id": plan_id,
            "milestone_id": a,
            "include_all_cases": true
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(run_agree["effective_milestone"]["source"], "plan");
    assert_eq!(run_agree["milestone_conflict"], false);

    // Conflicting explicit vs plan → 400
    let conflict = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&json!({
            "name": "Conflict",
            "plan_id": plan_id,
            "milestone_id": b,
            "include_all_cases": true
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(conflict.status(), StatusCode::BAD_REQUEST);

    // Campaign via iteration → source=campaign
    let campaign: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/campaigns"))
        .json(&json!({ "name": "Camp", "milestone_id": a }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let campaign_id = Uuid::parse_str(campaign["id"].as_str().unwrap()).unwrap();
    let iteration: Value = client
        .post(format!(
            "{base}/api/v1/projects/{project_id}/campaigns/{}/iterations",
            campaign["id"].as_str().unwrap()
        ))
        .json(&json!({ "name": "It1" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let iteration_id = Uuid::parse_str(iteration["id"].as_str().unwrap()).unwrap();

    let run_camp: Value = client
        .post(format!("{base}/api/v1/projects/{project_id}/runs"))
        .json(&json!({
            "name": "Camp run",
            "include_all_cases": true
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let run_id = Uuid::parse_str(run_camp["run"]["id"].as_str().unwrap()).unwrap();
    sqlx::query(r#"UPDATE test_runs SET iteration_id = $1 WHERE id = $2 AND project_id = $3"#)
        .bind(iteration_id)
        .bind(run_id)
        .bind(project_uuid)
        .execute(&pool)
        .await
        .unwrap();
    let _ = campaign_id;

    let got: Value = client
        .get(format!("{base}/api/v1/projects/{project_id}/runs/{run_id}"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(got["effective_milestone"]["source"], "campaign");
    assert_eq!(got["effective_milestone"]["id"], a);
    assert_eq!(got["milestone_conflict"], false);

    // Legacy conflict flag: explicit B while campaign derives A
    sqlx::query(r#"UPDATE test_runs SET milestone_id = $1 WHERE id = $2"#)
        .bind(Uuid::parse_str(b).unwrap())
        .bind(run_id)
        .execute(&pool)
        .await
        .unwrap();
    let got2: Value = client
        .get(format!("{base}/api/v1/projects/{project_id}/runs/{run_id}"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(got2["effective_milestone"]["source"], "campaign");
    assert_eq!(got2["effective_milestone"]["id"], a);
    assert_eq!(got2["milestone_conflict"], true);
}
