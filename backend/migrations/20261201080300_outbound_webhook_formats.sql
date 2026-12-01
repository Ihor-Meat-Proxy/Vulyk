-- Slack / Teams chat formats for outbound webhooks (#248).

ALTER TABLE outbound_webhook_endpoints
    ADD COLUMN IF NOT EXISTS format TEXT NOT NULL DEFAULT 'generic';

ALTER TABLE outbound_webhook_endpoints
    DROP CONSTRAINT IF EXISTS outbound_webhook_endpoints_format_check;

ALTER TABLE outbound_webhook_endpoints
    ADD CONSTRAINT outbound_webhook_endpoints_format_check
    CHECK (format IN ('generic', 'slack', 'teams'));
