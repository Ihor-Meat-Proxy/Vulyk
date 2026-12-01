# Integrations

Vulyk integrates with ALM tools, CI systems, and case importers without forking those products.

| Integration | Doc |
|-------------|-----|
| OpenProject (requirements / defects) | [openproject.md](openproject.md) |
| Jira Cloud / Server-DC | [jira.md](jira.md) |
| GitHub Issues (defects) | [github-issues.md](github-issues.md) |
| GitLab Issues (defects) | [gitlab-issues.md](gitlab-issues.md) |
| Linear (defects) | [linear.md](linear.md) |
| Azure Boards (defects) | [azure-boards.md](azure-boards.md) |
| Case importers (TestLink, TestRail, Xray, …) | [importers.md](importers.md) |
| CI result reporting (GitHub / GitLab) | [../guides/ci-integration.md](../guides/ci-integration.md) |
| CI ingest & triggers (legacy one-shot) | [../guides/ingest-and-ci.md](../guides/ingest-and-ci.md) |
| Automation Git repos | [../automation-repo.md](../automation-repo.md) |

Configure project integrations in the UI (**Admin** / project settings) or via `/api/v1/projects/{id}/integrations`.
