# GitLab Issues integration

Vulyk can file defects as **GitLab Issues**. Kind is `gitlab_issues` (distinct
from the CI provider `gitlab`).

## Configuration

| Field | Location | Description |
|-------|----------|-------------|
| `base_url` / `api_base` | row / `config` | Defaults to `https://gitlab.com/api/v4` |
| `project_id` (or `project`) | `config` | Numeric id or `group/project` path |
| `labels` | `config` | Optional label names (joined for create) |
| `token` (or `api_token`) | `secrets` | PAT with `api` scope |
| `fixture_defect` | `config` | Test-only fixture (no network) |

## Adapter

`backend/src/integrations/gitlab_issues.rs` implements `AlmIntegration`.
Create via `POST /api/v1/projects/{id}/defects` with `integration_id`.
