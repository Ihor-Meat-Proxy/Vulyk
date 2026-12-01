# Azure Boards integration

Vulyk can file defects as **Azure Boards** work items (`kind: azure_boards`)
via the Work Item Tracking REST API.

## Configuration

| Field | Location | Description |
|-------|----------|-------------|
| `base_url` / `api_base` | row / `config` | Defaults to `https://dev.azure.com` |
| `organization` (or `org`) | `config` | Azure DevOps organization |
| `project` | `config` | Project name |
| `work_item_type` | `config` | Defaults to `Bug` |
| `pat` (or `token`) | `secrets` | Personal access token with Work Items write |
| `fixture_defect` | `config` | Test-only fixture (no network) |

## Adapter

`backend/src/integrations/azure_boards.rs` implements `AlmIntegration`.
