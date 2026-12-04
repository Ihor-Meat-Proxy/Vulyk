pub mod admin;
pub mod api_docs;
pub mod attachments;
pub mod audit;
pub mod auth;
pub mod automation_repos;
pub mod backups;
pub mod campaigns;
pub mod cases;
pub mod chat_propose;
pub mod ci;
pub mod ci_report;
pub mod config_export;
pub mod configurations;
pub mod custom_fields;
pub mod datasets;
pub mod defects;
pub mod health;
pub mod imports;
pub mod ingest;
pub mod instance_settings;
pub mod integrations;
pub mod invites;
pub mod jobs;
pub mod llm;
pub mod memberships;
pub mod mfa;
pub mod milestones;
pub mod option_lists;
pub mod outbound_webhooks;
pub mod passkeys;
pub mod plans;
pub mod project_preferences;
pub mod projects;
pub mod reports;
pub mod requirements;
pub mod runs;
pub mod sample_data;
pub mod setup;
pub mod shared_steps;
pub mod sso_admin;
pub mod suites;
pub mod tags;
pub mod tokens;
pub mod updates;
pub mod users;
pub mod webhooks;

use axum::{middleware, Router};
use sqlx::PgPool;

use crate::auth::{bearer_middleware, AuthConfig, LoginThrottle, PasswordPolicy};
use crate::crypto::SecretsKey;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub secrets: SecretsKey,
    pub auth: AuthConfig,
    pub login_throttle: LoginThrottle,
    pub password_policy: PasswordPolicy,
}

pub fn app_router(state: AppState) -> Router {
    // Auth bootstrap/login/register/setup/SSO start+callback, health, and CI webhooks
    // stay open for probes / providers / first-run wizard.
    let protected = Router::new()
        .merge(projects::router())
        .merge(project_preferences::router())
        .merge(suites::router())
        .merge(cases::router())
        .merge(tags::router())
        .merge(shared_steps::router())
        .merge(datasets::router())
        .merge(configurations::router())
        .merge(milestones::router())
        .merge(defects::router())
        .merge(custom_fields::router())
        .merge(option_lists::router())
        .merge(config_export::router())
        .merge(plans::router())
        .merge(campaigns::router())
        .merge(runs::router())
        .merge(reports::router())
        .merge(attachments::router())
        .merge(requirements::router())
        .merge(integrations::router())
        .merge(imports::router())
        .merge(ingest::router())
        .merge(jobs::router())
        .merge(ci::router())
        .merge(ci_report::router())
        .merge(outbound_webhooks::router())
        .merge(llm::router())
        .merge(chat_propose::router())
        .merge(automation_repos::router())
        .merge(tokens::router())
        .merge(users::router())
        .merge(memberships::router())
        .merge(invites::router())
        .merge(admin::router())
        .merge(audit::router())
        .merge(sample_data::router())
        .merge(backups::router())
        .merge(sso_admin::router())
        .merge(instance_settings::router())
        .merge(updates::router())
        .layer(middleware::from_fn_with_state(
            state.clone(),
            bearer_middleware,
        ));

    Router::new()
        .merge(health::router())
        .merge(auth::router())
        .merge(setup::router())
        .merge(instance_settings::public_router())
        .merge(webhooks::router())
        .merge(protected)
        .merge(api_docs::router())
        .with_state(state)
}
