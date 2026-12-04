-- Seed SAML SP provider stub (disabled until configured).
INSERT INTO sso_providers (
    provider_key,
    display_name,
    issuer_url,
    authorization_endpoint,
    scopes,
    extra_config
)
VALUES (
    'saml',
    'SAML 2.0',
    NULL,
    NULL,
    'saml',
    '{}'::jsonb
)
ON CONFLICT (provider_key) DO NOTHING;