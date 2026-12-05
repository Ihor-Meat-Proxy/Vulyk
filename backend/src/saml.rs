//! SAML 2.0 Service Provider (HTTP-Redirect login + HTTP-POST ACS).

use std::time::{Duration, SystemTime};

use saml::{
    binding::post::decode as post_decode, Attribute, AuthnContextClassRef, Binding, C14nAlgorithm,
    ConsumeAuthnRequestWire, ConsumeResponse, DigestAlgorithm, Dispatch, Endpoint,
    IdentityProvider, IdentityProviderConfig, IdpAssertionSigning, IdpDescriptor, IssueResponse,
    KeyPair, LoginTracker, NameId, NameIdFormat, PeerCryptoPolicy, ServiceProvider,
    ServiceProviderConfig, SignatureAlgorithm, SpDescriptor, SpWantSigned, SsoResponseBinding,
    SsoResponseDispatch, SsoResponseEndpoint, StartLogin, X509Certificate,
};
use serde_json::json;
use sqlx::PgPool;
use tracing::debug;

use crate::crypto::SecretsKey;
use crate::error::{AppError, AppResult};
use crate::models::User;
use crate::sso::{self, AuthStart, SsoIdentity, SsoProvider};

const TRACKER_LABEL: &str = "vulyk-saml-login-tracker-v1";
const TRACKER_MAX_AGE: Duration = Duration::from_secs(15 * 60);
const CLOCK_SKEW: Duration = Duration::from_secs(120);

/// Self-signed RSA-2048 IdP cert (CN=saml-test) matching [`FIXTURE_IDP_KEY_PEM`].
/// Same vector as the `saml` crate's unit-test fixtures (MIT OR Apache-2.0).
pub const FIXTURE_IDP_CERT_PEM: &str = "-----BEGIN CERTIFICATE-----
MIIDCzCCAfOgAwIBAgIUMOn0qquTgAJJwHbKm2N1V464CDIwDQYJKoZIhvcNAQEL
BQAwFDESMBAGA1UEAwwJc2FtbC10ZXN0MCAXDTI2MDUyNjIxMzcwMVoYDzIxMjYw
NTAyMjEzNzAxWjAUMRIwEAYDVQQDDAlzYW1sLXRlc3QwggEiMA0GCSqGSIb3DQEB
AQUAA4IBDwAwggEKAoIBAQDaqL2wBXPWOtBqKErO58ddEa8L9r7OlI1Gh+SseXo1
ZYYH/cISplLMqch8SWk0rH4Aeg1/dcGYATVHYisToko785FphNiAVN3Mz4sL99lU
G7kogP88Beoe0N0s5o8Q53OXD2mHiLwkds0SoH5p8ghlM+Spw1gSq70+MJGKnaBS
O1XocupxARVb1MYhGnDDbJYAip2P2/eg0M7TPi4Kwe6yRndRbcTzKltTOECKaUBU
RbdE6fkwegMNOZ7vivQYsNUkrrgDYjEIKh8bmSsI61vNNhYJpdgja0UHnfguKinX
vF0GlFdtAWn9N8i+d7BfHyaj4TWjqRL8xM5ThM7Cts7BAgMBAAGjUzBRMB0GA1Ud
DgQWBBSyw8b031HFXwOSpE0SzavfT1RHxjAfBgNVHSMEGDAWgBSyw8b031HFXwOS
pE0SzavfT1RHxjAPBgNVHRMBAf8EBTADAQH/MA0GCSqGSIb3DQEBCwUAA4IBAQDG
Tn/w5sMK7ceNJa1jAwJKdhumlwknBP3ifozKX3ikmdU+yAs4W1iiGXtaZaL9tv6/
Pg9YXJBJaEO5tyH/xwEjH7+QDqrCIZ77ljZk0Qf0Rl3jdUnnR6TGF4+ToKtN+uG0
gZwXRBtjo+B/hL5mxP72/AHqvowVGblTzuefruuEUs/2bOD11XjW7wKl7kzYLZ65
kj8IXjzTetBlAqqhmQrEmIwVAtcURS+lfLvl7QZVvRwuKadvIa63kJSybV51oahN
08amDJRd0NXHBYHpPlCCUwujcTw2aBGzRgR+Pkx/kJSTOcx4+QZiYBB3BCvYhzg5
UkTEs4+5J1kgDIklDumS
-----END CERTIFICATE-----";

/// PKCS#8 PEM matching [`FIXTURE_IDP_CERT_PEM`].
pub const FIXTURE_IDP_KEY_PEM: &str = "-----BEGIN PRIVATE KEY-----
MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQDaqL2wBXPWOtBq
KErO58ddEa8L9r7OlI1Gh+SseXo1ZYYH/cISplLMqch8SWk0rH4Aeg1/dcGYATVH
YisToko785FphNiAVN3Mz4sL99lUG7kogP88Beoe0N0s5o8Q53OXD2mHiLwkds0S
oH5p8ghlM+Spw1gSq70+MJGKnaBSO1XocupxARVb1MYhGnDDbJYAip2P2/eg0M7T
Pi4Kwe6yRndRbcTzKltTOECKaUBURbdE6fkwegMNOZ7vivQYsNUkrrgDYjEIKh8b
mSsI61vNNhYJpdgja0UHnfguKinXvF0GlFdtAWn9N8i+d7BfHyaj4TWjqRL8xM5T
hM7Cts7BAgMBAAECggEABncvn7czjwm/bKorFx3lqF/73PbTesyL9mJRjdOMPGy3
d0BGxzIll+Fr2Rf7HUh989HoGQUgf7gGbSlPFIYrm4T232fDFp1bzyDyb7zJD3p/
4b2Zvnq+yuE6bwfUwmdTpMt6/3vYs1vTccnu3v9eBe8QQ4BQGAI9xutc/Fwvl8rV
FZ+/Ze07Mbbxk9f+PROFI/xCopwup1/rMBuN5CEgaL1uZmZPl9snVADjMkn2TluV
XeS01xq7ahpJxjr/tIl5XgFC/214DpLLUxgxGPvKnvPOaUsSwnWZ0S2Se8VJsa7p
i/jM4R/VXa5j52kIDOf8gojg+7BxoRxCqxTzSJl9CQKBgQD/cO2rbHA/bj81xebh
Th5DzJHFdDQJEjPqg8E2jBKrUKli0LsH0WmtNozVjv2RrB4VU5dJmGINJu26i5p/
rbkhtoCfZqoCyWnz1pbHPHoe2OSQhIUv2Srd/VhbvqNTjAMdebnFH+s/ewrxlh9S
kpY8leANhIRJfYzkHylkHocNSQKBgQDbIzYMFd7oywEj3IE+LCLQXHEbwxrPfR23
rC0gfR0RseupxNosMTnHNRjF7bXg+qKO6AQ8MZaYgfyUjELDgpLrKhBOc84HgAvD
HuUz3xVlWIdOQS3LcReHjN7tyFjR+SUYywuRiPNskyZOfWlt8LnvjPy2Xx/bcHht
Vooqe2WNuQKBgBUmEmdo+PondJBNLEpnH1ZZr4/7iPtfSHEYK30Kp9kLOpr10SZa
jjdLFunvhsryxyLY4uOy/Bs+p9wUBtyfU36ZD5ki9Nx6NI19rMoeFbZMGtBkSGqn
vkbW3OPrqrYWF4PvOhQ6Ck4dL9DErx81B79IYV59JD65aFrSwaiKZoARAoGBANmE
DfXZD7ZLKwqJqdAoxzXDTJKeC1LBgmn6gaCqD9ysmpudRmJvSkauMbTly49RuWHY
c7u8DRu8ixZ4Uxz10xeSXTVCRdO0CfjYBfKDER3TzhqjH+28h/qIng+wullR0LzX
btg69EVlmrR2T9xNAoMBkycDLQAIl8EQEX0xlxAhAoGAWNKS/mkM7OTHp1sOzcZ+
3qNoH4s30zdYQAmSwdgZDe+LcCnvZn8IsxsR5aaJYbYFeziAeB+PVMfTdcW89/Qn
72b0KDgBZ9FpLMzYg86nuAZ0moDgg2hY49e+XD6VYVwiPWO5VL4CE+HGyfOsqgDx
K0dYsJzrrDnL23ajO1yzAak=
-----END PRIVATE KEY-----";

/// ACS URL for this instance (`{base}/api/v1/auth/sso/saml/acs`).
pub fn acs_url(base_url: &str) -> String {
    let base = base_url.trim_end_matches('/');
    format!("{base}/api/v1/auth/sso/saml/acs")
}

pub fn sp_metadata_url(base_url: &str) -> String {
    let base = base_url.trim_end_matches('/');
    format!("{base}/api/v1/auth/sso/saml/metadata")
}

/// Emit SP metadata XML for the configured SAML provider.
pub fn metadata_xml(provider: &SsoProvider, base_url: &str) -> AppResult<String> {
    let sp = build_service_provider(provider, base_url)?;
    sp.metadata_xml(false)
        .map_err(|e| AppError::BadRequest(format!("SAML metadata: {e}")))
}

fn build_service_provider(provider: &SsoProvider, base_url: &str) -> AppResult<ServiceProvider> {
    if provider.client_id.is_empty() {
        return Err(AppError::BadRequest(
            "SAML SP entity ID (client_id) not configured".into(),
        ));
    }
    let acs = acs_url(base_url);
    let config = ServiceProviderConfig {
        entity_id: provider.client_id.clone(),
        acs: vec![SsoResponseEndpoint::post(acs.clone(), 0, true)],
        slo: vec![],
        name_id_formats: vec![
            NameIdFormat::EmailAddress,
            NameIdFormat::Persistent,
            NameIdFormat::Transient,
            NameIdFormat::Unspecified,
        ],
        signing_key: None,
        decryption_key: None,
        sign_authn_requests: provider
            .extra_config
            .get("sign_authn_requests")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        want_signed: SpWantSigned {
            response: false,
            assertions: true,
        },
        allow_unsolicited: false,
        default_peer_crypto_policy: PeerCryptoPolicy::strong_defaults(),
        verifier: None,
        outbound_signature_algorithm: SignatureAlgorithm::RsaSha256,
        outbound_digest_algorithm: DigestAlgorithm::Sha256,
    };
    ServiceProvider::new(config).map_err(|e| AppError::BadRequest(format!("SAML SP config: {e}")))
}

fn idp_metadata_xml(provider: &SsoProvider) -> AppResult<Vec<u8>> {
    let entity_id = provider
        .issuer_url
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            AppError::BadRequest("SAML IdP entity ID (issuer_url) not configured".into())
        })?;
    let sso_url = provider
        .authorization_endpoint
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            AppError::BadRequest("SAML IdP SSO URL (authorization_endpoint) not configured".into())
        })?;
    let cert_b64 = idp_signing_cert_b64(provider)?;
    let xml = format!(
        r#"<EntityDescriptor xmlns="urn:oasis:names:tc:SAML:2.0:metadata"
     entityID="{entity_id}">
  <IDPSSODescriptor protocolSupportEnumeration="urn:oasis:names:tc:SAML:2.0:protocol">
    <KeyDescriptor use="signing">
      <ds:KeyInfo xmlns:ds="http://www.w3.org/2000/09/xmldsig#">
        <ds:X509Data>
          <ds:X509Certificate>{cert_b64}</ds:X509Certificate>
        </ds:X509Data>
      </ds:KeyInfo>
    </KeyDescriptor>
    <SingleSignOnService
      Binding="urn:oasis:names:tc:SAML:2.0:bindings:HTTP-Redirect"
      Location="{sso_url}"/>
    <SingleSignOnService
      Binding="urn:oasis:names:tc:SAML:2.0:bindings:HTTP-POST"
      Location="{sso_url}"/>
  </IDPSSODescriptor>
</EntityDescriptor>"#
    );
    Ok(xml.into_bytes())
}

fn idp_descriptor(provider: &SsoProvider) -> AppResult<IdpDescriptor> {
    let xml = idp_metadata_xml(provider)?;
    IdpDescriptor::from_metadata_xml(&xml)
        .map_err(|e| AppError::BadRequest(format!("SAML IdP metadata: {e}")))
}

fn idp_signing_cert_b64(provider: &SsoProvider) -> AppResult<String> {
    let pem = provider
        .extra_config
        .get("idp_x509_certificate")
        .or_else(|| provider.extra_config.get("idp_certificate"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| {
            AppError::BadRequest(
                "SAML IdP signing certificate missing in extra_config.idp_x509_certificate".into(),
            )
        })?;
    Ok(pem_to_cert_body(pem))
}

fn pem_to_cert_body(pem: &str) -> String {
    pem.lines()
        .filter(|line| {
            !line.starts_with("-----BEGIN") && !line.starts_with("-----END") && !line.is_empty()
        })
        .collect::<String>()
}

/// Begin SAML HTTP-Redirect login; stores relay state + sealed login tracker.
pub async fn start_authorization(
    pool: &PgPool,
    provider: &SsoProvider,
    redirect_to: Option<&str>,
    base_url: &str,
    secrets: &SecretsKey,
) -> AppResult<AuthStart> {
    if !provider.enabled {
        return Err(AppError::BadRequest("SSO provider is disabled".into()));
    }
    let sp = build_service_provider(provider, base_url)?;
    let idp = idp_descriptor(provider)?;

    let relay_state = sso::random_urlsafe(32);
    let start = sp
        .start_login(
            &idp,
            StartLogin {
                relay_state: Some(&relay_state),
                binding: Binding::HttpRedirect,
                force_authn: false,
                is_passive: false,
                requested_name_id_format: None,
                requested_authn_context: None,
                acs_index: None,
                acs_url: None,
                response_binding: Some(SsoResponseBinding::HttpPost),
            },
        )
        .map_err(|e| AppError::BadRequest(format!("SAML AuthnRequest: {e}")))?;

    let tracker_blob = start
        .tracker
        .to_payload()
        .seal(&secrets.derive_key32(TRACKER_LABEL))
        .map_err(|e| AppError::Internal(format!("SAML tracker seal: {e}")))?;

    let expires_at = chrono::Utc::now() + chrono::Duration::minutes(15);
    sqlx::query(
        r#"INSERT INTO oauth_states (state, provider_id, nonce, redirect_to, code_verifier, expires_at)
           VALUES ($1, $2, $3, $4, NULL, $5)"#,
    )
    .bind(&relay_state)
    .bind(provider.id)
    .bind(&tracker_blob)
    .bind(redirect_to)
    .bind(expires_at)
    .execute(pool)
    .await?;

    let authorize_url = match start.dispatch {
        Dispatch::Redirect(url) => url.to_string(),
        Dispatch::Post(_) => {
            return Err(AppError::Internal(
                "SAML start_login returned POST binding".into(),
            ));
        }
    };

    Ok(AuthStart {
        authorize_url,
        state: relay_state,
    })
}

/// Mint a signed HTTP-POST `SAMLResponse` for an AuthnRequest redirect URL from
/// [`start_authorization`]. Used by API coverage to exercise ACS success (307).
pub fn fixture_signed_acs_post(
    provider: &SsoProvider,
    base_url: &str,
    authorize_url: &str,
    subject_email: &str,
) -> AppResult<(String, Option<String>)> {
    let idp_entity = provider
        .issuer_url
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::BadRequest("fixture needs issuer_url".into()))?;
    let sso_url = provider
        .authorization_endpoint
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::BadRequest("fixture needs authorization_endpoint".into()))?;

    let signing_key = KeyPair::from_pkcs8_pem(FIXTURE_IDP_KEY_PEM.as_bytes())
        .map_err(|e| AppError::Internal(format!("fixture IdP key: {e}")))?
        .with_certificate(
            X509Certificate::from_pem(FIXTURE_IDP_CERT_PEM.as_bytes())
                .map_err(|e| AppError::Internal(format!("fixture IdP cert: {e}")))?,
        )
        .map_err(|e| AppError::Internal(format!("fixture IdP key/cert: {e}")))?;

    let idp = IdentityProvider::new(IdentityProviderConfig {
        entity_id: idp_entity.into(),
        sso: vec![
            Endpoint::redirect(sso_url, 0, true),
            Endpoint::post(sso_url, 1, false),
        ],
        slo: vec![],
        artifact_resolution: vec![],
        supported_name_id_formats: vec![NameIdFormat::EmailAddress, NameIdFormat::Persistent],
        default_name_id_format: NameIdFormat::EmailAddress,
        signing_key,
        decryption_key: None,
        want_authn_requests_signed: false,
        assertion_signing: IdpAssertionSigning {
            sign_responses: false,
            sign_assertions: true,
        },
        encrypt_assertions_when_possible: false,
        default_session_duration: Duration::from_secs(3600),
        max_authn_request_age: IdentityProviderConfig::DEFAULT_MAX_AUTHN_REQUEST_AGE,
        default_peer_crypto_policy: PeerCryptoPolicy::strong_defaults(),
        verifier: None,
        outbound_signature_algorithm: SignatureAlgorithm::RsaSha256,
        outbound_digest_algorithm: DigestAlgorithm::Sha256,
        outbound_c14n: C14nAlgorithm::ExclusiveCanonical,
    })
    .map_err(|e| AppError::Internal(format!("fixture IdP: {e}")))?;

    let sp_xml = metadata_xml(provider, base_url)?;
    let sp = SpDescriptor::from_metadata_xml(sp_xml.as_bytes())
        .map_err(|e| AppError::Internal(format!("fixture SP metadata: {e}")))?;

    let authn_url = url::Url::parse(authorize_url)
        .map_err(|e| AppError::BadRequest(format!("fixture authorize URL: {e}")))?;
    let query = authn_url
        .query()
        .ok_or_else(|| AppError::BadRequest("fixture authorize URL missing query".into()))?;
    let now = SystemTime::now();
    let parsed = idp
        .consume_authn_request_wire(ConsumeAuthnRequestWire {
            sp: &sp,
            peer_crypto_policy: None,
            max_authn_request_age: None,
            wire_body: query.as_bytes(),
            binding: Binding::HttpRedirect,
            relay_state: None,
            expected_destination: sso_url,
            now,
            clock_skew: CLOCK_SKEW,
        })
        .map_err(|e| AppError::BadRequest(format!("fixture AuthnRequest: {e}")))?;

    let dispatch = idp
        .issue_response(IssueResponse {
            sp: &sp,
            in_response_to: &parsed,
            name_id: NameId::email(subject_email),
            attributes: vec![Attribute::email(subject_email)],
            authn_instant: now,
            session_index: format!("sess-{}", sso::random_urlsafe(8)),
            session_not_on_or_after: Some(now + Duration::from_secs(3600)),
            authn_context_class_ref: AuthnContextClassRef::PasswordProtectedTransport,
            force_encrypt_assertion: Some(false),
            now,
            assertion_lifetime: Duration::from_secs(300),
            subject_confirmation_lifetime: Duration::from_secs(300),
            holder_of_key_cert: None,
        })
        .map_err(|e| AppError::Internal(format!("fixture IssueResponse: {e}")))?;

    let SsoResponseDispatch::Post(form) = dispatch else {
        return Err(AppError::Internal(
            "fixture expected HTTP-POST SAMLResponse".into(),
        ));
    };
    Ok((form.saml_response, form.relay_state))
}

#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
pub struct AcsForm {
    #[serde(rename = "SAMLResponse")]
    pub saml_response: String,
    #[serde(rename = "RelayState")]
    pub relay_state: Option<String>,
}

/// Validate SAMLResponse at ACS, link or provision user.
pub async fn handle_acs(
    pool: &PgPool,
    secrets: &SecretsKey,
    provider: &SsoProvider,
    base_url: &str,
    form: &AcsForm,
) -> AppResult<(User, Option<String>)> {
    if !provider.enabled {
        return Err(AppError::Forbidden("SSO provider disabled".into()));
    }

    let relay_state = form
        .relay_state
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::BadRequest("missing RelayState".into()))?;

    let row = sqlx::query_as::<_, (String, Option<String>)>(
        r#"SELECT nonce, redirect_to
           FROM oauth_states
           WHERE state = $1 AND provider_id = $2 AND expires_at > NOW()"#,
    )
    .bind(relay_state)
    .bind(provider.id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("invalid or expired SAML relay state".into()))?;

    sqlx::query("DELETE FROM oauth_states WHERE state = $1 AND provider_id = $2")
        .bind(relay_state)
        .bind(provider.id)
        .execute(pool)
        .await?;

    let tracker = LoginTracker::open(
        &row.0,
        &secrets.derive_key32(TRACKER_LABEL),
        SystemTime::now(),
        TRACKER_MAX_AGE,
    )
    .map_err(|e| AppError::Unauthorized(format!("SAML login tracker: {e}")))?;

    let sp = build_service_provider(provider, base_url)?;
    let idp = idp_descriptor(provider)?;
    let destination = acs_url(base_url);

    let decoded = post_decode(&form.saml_response, form.relay_state.as_deref())
        .map_err(|e| AppError::Unauthorized(format!("SAMLResponse decode: {e}")))?;

    let identity = sp
        .consume_response(ConsumeResponse {
            idp: &idp,
            peer_crypto_policy: None,
            saml_response: &decoded.xml,
            binding: SsoResponseBinding::HttpPost,
            relay_state: form.relay_state.as_deref(),
            tracker: Some(&tracker),
            expected_destination: &destination,
            now: SystemTime::now(),
            clock_skew: CLOCK_SKEW,
            replay_cache: None,
            replay_mode: saml::ReplayMode::All,
            holder_of_key_cert: None,
        })
        .map_err(|e| AppError::Unauthorized(format!("SAML assertion: {e}")))?;

    debug!(
        assertion_id = %identity.assertion_id(),
        subject = %identity.name_id().value,
        "SAML identity consumed"
    );

    let sso_identity = map_identity(&identity, &decoded.xml, provider)?;
    let user = sso::link_or_provision(pool, provider, &sso_identity).await?;
    sso::apply_jit_membership(pool, provider, user.id, &sso_identity.groups).await?;
    Ok((user, row.1))
}

fn map_identity(
    identity: &saml::Identity,
    assertion_xml: &[u8],
    provider: &SsoProvider,
) -> AppResult<SsoIdentity> {
    let subject = identity.name_id().value.clone();
    let attrs = identity.attributes();

    let email_attr_names = attribute_names(
        provider,
        "email",
        &[
            "email",
            "mail",
            "Email",
            "urn:oid:0.9.2342.19200300.100.1.3",
        ],
    );
    let display_attr_names =
        attribute_names(provider, "display_name", &["displayName", "name", "cn"]);
    let groups_attr_names = attribute_names(provider, "groups", &["groups", "memberOf", "Group"]);

    let mut email = first_attribute(attrs, &email_attr_names);
    let mut email_verified = false;

    if email.is_none() && identity.name_id().format == NameIdFormat::EmailAddress {
        email = Some(subject.clone());
        email_verified = true;
    }

    if let Some(flag_name) = provider
        .extra_config
        .get("email_verified_attribute")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    {
        if let Some(vals) = first_attribute_values(attrs, &[flag_name.to_string()]) {
            email_verified = vals.iter().any(|v| truthy(v));
        }
    } else if email.is_some() && identity.name_id().format == NameIdFormat::EmailAddress {
        email_verified = true;
    } else if email.is_some() {
        // Attribute-based email: require explicit verified flag or default permissive for enterprise IdPs.
        email_verified = provider
            .extra_config
            .get("trust_email_attributes")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
    }

    let display_name = first_attribute(attrs, &display_attr_names);
    let groups = first_attribute_values(attrs, &groups_attr_names).unwrap_or_default();

    let raw = json!({
        "name_id": subject,
        "attributes": attrs.iter().map(|a| json!({
            "name": a.name,
            "values": a.values,
        })).collect::<Vec<_>>(),
        "assertion_xml_len": assertion_xml.len(),
    });

    Ok(SsoIdentity {
        subject,
        email,
        email_verified,
        display_name,
        groups,
        raw,
    })
}

fn attribute_names<'a>(provider: &SsoProvider, key: &str, defaults: &'a [&'a str]) -> Vec<String> {
    provider
        .extra_config
        .get("attribute_map")
        .and_then(|m| m.get(key))
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .filter(|v: &Vec<String>| !v.is_empty())
        .unwrap_or_else(|| defaults.iter().map(|s| (*s).to_string()).collect())
}

fn first_attribute(attrs: &[saml::Attribute], names: &[String]) -> Option<String> {
    first_attribute_values(attrs, names).and_then(|mut v| v.pop())
}

fn first_attribute_values(attrs: &[saml::Attribute], names: &[String]) -> Option<Vec<String>> {
    let lower_names: Vec<String> = names.iter().map(|n| n.to_ascii_lowercase()).collect();
    for attr in attrs {
        let name_l = attr.name.to_ascii_lowercase();
        let friendly = attr
            .friendly_name
            .as_deref()
            .map(|s| s.to_ascii_lowercase());
        if lower_names
            .iter()
            .any(|n| *n == name_l || friendly.as_deref() == Some(n.as_str()))
            && !attr.values.is_empty()
        {
            return Some(attr.values.clone());
        }
    }
    None
}

fn truthy(s: &str) -> bool {
    matches!(
        s.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "on"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    use std::time::{Duration, UNIX_EPOCH};

    fn fixed_now() -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(1_700_000_000)
    }

    fn fixture_provider(cert_pem: &str) -> SsoProvider {
        SsoProvider {
            id: uuid::Uuid::new_v4(),
            provider_key: "saml".into(),
            display_name: "SAML".into(),
            enabled: true,
            issuer_url: Some("https://idp.example.com".into()),
            authorization_endpoint: Some("https://idp.example.com/sso".into()),
            token_endpoint: None,
            userinfo_endpoint: None,
            jwks_uri: None,
            client_id: "https://vulyk.example.com/saml".into(),
            client_secret_ciphertext: None,
            client_secret_nonce: None,
            scopes: "saml".into(),
            extra_config: json!({ "idp_x509_certificate": cert_pem }),
            default_role: crate::auth::ProjectRole::Viewer,
            group_role_mapping: Value::Object(Default::default()),
            allowed_email_domains: vec![],
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    #[test]
    fn redirect_start_includes_saml_request() {
        let base = "https://vulyk.example.com";
        let provider = fixture_provider(FIXTURE_IDP_CERT_PEM);
        let sp = build_service_provider(&provider, base).expect("sp");
        let idp_desc = idp_descriptor(&provider).expect("idp desc");
        let start = sp
            .start_login(
                &idp_desc,
                StartLogin {
                    relay_state: Some("relay-test"),
                    binding: Binding::HttpRedirect,
                    force_authn: false,
                    is_passive: false,
                    requested_name_id_format: None,
                    requested_authn_context: None,
                    acs_index: None,
                    acs_url: None,
                    response_binding: Some(SsoResponseBinding::HttpPost),
                },
            )
            .expect("start");
        let Dispatch::Redirect(url) = start.dispatch else {
            panic!("expected HTTP-Redirect dispatch");
        };
        let query = url.query().expect("query");
        assert!(
            query.contains("SAMLRequest="),
            "redirect must carry SAMLRequest"
        );
    }

    #[test]
    fn rejects_unsigned_garbage_response() {
        let base = "https://vulyk.example.com";
        let provider = fixture_provider(FIXTURE_IDP_CERT_PEM);
        let sp = build_service_provider(&provider, base).expect("sp");
        let idp_desc = idp_descriptor(&provider).expect("idp");
        let garbage = b"<samlp:Response xmlns:samlp=\"urn:oasis:names:tc:SAML:2.0:protocol\"></samlp:Response>";
        let err = sp
            .consume_response(ConsumeResponse {
                idp: &idp_desc,
                peer_crypto_policy: None,
                saml_response: garbage,
                binding: SsoResponseBinding::HttpPost,
                relay_state: None,
                tracker: None,
                expected_destination: &acs_url(base),
                now: fixed_now(),
                clock_skew: CLOCK_SKEW,
                replay_cache: None,
                replay_mode: saml::ReplayMode::All,
                holder_of_key_cert: None,
            })
            .expect_err("must fail");
        let msg = format!("{err:?}");
        assert!(
            !msg.is_empty(),
            "unsigned response must not succeed authentication"
        );
    }

    #[test]
    fn metadata_contains_acs_and_entity_id() {
        let provider = SsoProvider {
            id: uuid::Uuid::new_v4(),
            provider_key: "saml".into(),
            display_name: "SAML".into(),
            enabled: false,
            issuer_url: None,
            authorization_endpoint: None,
            token_endpoint: None,
            userinfo_endpoint: None,
            jwks_uri: None,
            client_id: "urn:vulyk:sp".into(),
            client_secret_ciphertext: None,
            client_secret_nonce: None,
            scopes: "saml".into(),
            extra_config: json!({}),
            default_role: crate::auth::ProjectRole::Viewer,
            group_role_mapping: Value::Object(Default::default()),
            allowed_email_domains: vec![],
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        let xml = metadata_xml(&provider, "https://vulyk.example.com").expect("metadata");
        assert!(xml.contains("urn:vulyk:sp"));
        assert!(xml.contains("/api/v1/auth/sso/saml/acs"));
    }

    #[test]
    fn pem_to_cert_body_strips_headers() {
        let body = pem_to_cert_body("-----BEGIN CERTIFICATE-----\nQUJD\n-----END CERTIFICATE-----");
        assert_eq!(body, "QUJD");
    }
}
