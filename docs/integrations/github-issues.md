# GitHub Issues integration

Vulyk can file defects as **GitHub Issues** via the Issues REST API. Kind is
`github_issues` (distinct from the CI provider `github`). This repository does
**not** open issues against arbitrary upstreams from agent workflows—operators
configure a project integration with a PAT scoped to the target repo.

## Mapping

| Vulyk concept | GitHub |
|---------------|--------|
| Defect | Issue |
| `external_key` | `#N` (issue number) |
| `external_url` | `html_url` |

Requirements search/import for GitHub Issues is optional in this release (empty
search returns no rows unless `fixture_requirements` is set for tests).

## Configuration

Create an integration with `kind: "github_issues"`:

| Field | Location | Description |
|-------|----------|-------------|
| `base_url` / `api_base` | row / `config` | Defaults to `https://api.github.com` (GitHub Enterprise: set API host) |
| `owner` | `config` | Repository owner |
| `repo` | `config` | Repository name |
| `labels` | `config` | Optional array of label names applied on create |
| `token` (or `api_token`) | `secrets` | Fine-grained or classic PAT with Issues write |
| `fixture_defect` / `fixture_requirements` | `config` | Test-only fixtures (no network) |

## API (Vulyk)

- `POST /api/v1/projects/{id}/defects` with `integration_id` (+ optional `result_id`)
- `POST /api/v1/projects/{id}/defects:link` to attach an existing issue URL/key

Successful create/link dual-writes a row into `external_links` (`entity_type=defect`)
while keeping `defects.external_*` columns for the Defects UI.

## Adapter

`backend/src/integrations/github_issues.rs` implements `AlmIntegration`.
