# Outbound webhooks

Project-scoped HTTPS endpoints receive JSON when cases, runs, results, or defects
change. Choose a **format** per endpoint: generic (signed Vulyk envelope), Slack
Incoming Webhook, or Microsoft Teams Incoming Webhook / Connector.

## Setup

1. Open **Settings → Outbound webhooks** (requires **manage CI config** on the project).
2. Create an endpoint: name, public HTTPS URL, format, and event checkboxes.
3. For **generic**, copy the signing secret when shown — it is not returned again
   (use **rotate secret** on update to mint a new one). For **slack** / **teams**,
   the incoming-webhook URL is the credential; HMAC is not sent.

## Formats

| Format | Body | Signature |
| --- | --- | --- |
| `generic` (default) | Vulyk envelope (`id`, `event`, `created_at`, `project_id`, `data`) | `X-Vulyk-Signature: sha256=<hex>` |
| `slack` | Slack Incoming Webhook (`text` + Block Kit) | omitted |
| `teams` | Office 365 MessageCard | omitted |

Create via **Settings → Outbound webhooks** (format select) or API
`"format": "slack"` / `"teams"`.

## Events

| Event | When |
| --- | --- |
| `case.created` | Case created |
| `case.updated` | Case updated |
| `case.deleted` | Case deleted |
| `run.created` | Run created |
| `run.updated` | Run updated |
| `run.failed` | Run status becomes `failed` (also emits `run.updated`) |
| `result.created` | Batch ingest inserted results (summary: `inserted`, `run_id`) |
| `defect.created` | Defect filed or linked |
| `webhook.test` | Test button only |

## Delivery (generic)

POST body:

```json
{
  "id": "<delivery-uuid>",
  "event": "case.created",
  "created_at": "2026-11-17T09:00:00Z",
  "project_id": "<uuid>",
  "data": { }
}
```

Headers: `Content-Type: application/json`, `X-Vulyk-Signature: sha256=<hex>` (generic only),
`X-Vulyk-Event`, `X-Vulyk-Delivery`, `User-Agent: Vulyk-Webhooks/0.6`.

Verify HMAC-SHA256 over the raw body with the endpoint secret (same `sha256=` format as GitHub webhooks).

Retries use the shared jobs queue (up to 8 attempts). **4xx** responses (except **429**) mark the delivery failed without further retries. View deliveries per endpoint and **redeliver** from Settings or `POST /api/v1/projects/{project_id}/outbound-webhooks/deliveries/{delivery_id}/redeliver`.

Outbound URLs follow the same SSRF/egress policy as CI and automation remotes (HTTPS; private hosts only in lab with `VULYK_EGRESS_ALLOW_PRIVATE=1`).

## API

See OpenAPI tag `outbound-webhooks` in `/api/docs` or [API user guide](../user/api.md).
