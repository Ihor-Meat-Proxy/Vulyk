# Linear integration

Vulyk can file defects as **Linear** issues (`kind: linear`) via GraphQL
`issueCreate`.

## Configuration

| Field | Location | Description |
|-------|----------|-------------|
| `base_url` / `api_url` | row / `config` | Defaults to `https://api.linear.app/graphql` |
| `team_id` | `config` | Linear team UUID |
| `api_key` (or `token`) | `secrets` | Linear personal API key |
| `fixture_defect` | `config` | Test-only fixture (no network) |

## Adapter

`backend/src/integrations/linear.rs` implements `AlmIntegration`.
