# LLM providers (W9)

Vulyk can call local and cloud LLMs to:

1. **Generate test cases** from requirements text, linked requirements, selected cases / repo files / uploaded docs, or a **PR/branch diff**  
2. **Generate automation** (Playwright or pytest) from existing cases  
3. **Chat with your tests** — project-scoped Q&A, plus propose/create cases and requirements after confirmation  

## Providers

| Id | Notes |
|----|--------|
| `ollama` | Local Ollama OpenAI-compatible endpoint |
| `openai_compatible` | Unsloth / vLLM / any `/v1/chat/completions` server |
| `openrouter` | OpenRouter |
| `anthropic` | Anthropic Claude Messages API |
| `gemini` | Google Gemini `generateContent` |
| `openai` | OpenAI Chat Completions |
| `xai` | xAI Grok (OpenAI-compatible) |
| `mock` | Deterministic offline provider for tests / demos |

Configure per project under gear → **Admin settings** → **LLM providers**, or via:

- `GET /api/v1/llm/providers`
- `CRUD /api/v1/projects/{id}/llm/configs`
- `POST /api/v1/projects/{id}/llm/generate-cases` — accepts optional `case_ids`, `repo_id` + path filters / `file_paths`, `document_ids`, `token_budget` in addition to `requirements_text` / `requirement_ids`
- `POST /api/v1/projects/{id}/llm/context-preview` — resolve the same selection into ordered chunks with approximate tokens vs budget (`selected` flags)
- `CRUD /api/v1/projects/{id}/llm/context-presets` — save/load named selection payloads per project
- `CRUD /api/v1/projects/{id}/documents` — MVP project documents (**text/plain** / **text/markdown** only; content stored in `project_documents`, not the attachments table)
- `POST /api/v1/projects/{id}/llm/diff-preview` — list changed files + token budget for a PR/branch
- `POST /api/v1/projects/{id}/llm/generate-cases-from-diff` — generate drafts from a selected diff
- `GET /api/v1/automation-repos/{id}/pulls` — open PRs/MRs (GitHub, GitLab, Forgejo/Gitea)
- `POST /api/v1/projects/{id}/llm/generate-code`
- `POST /api/v1/projects/{id}/llm/ask` — plain Q&A
- `POST /api/v1/projects/{id}/llm/chat` — Q&A **or** propose cases/requirements (JSON-schema / tool fallback)
- `POST /api/v1/projects/{id}/llm/chat/confirm` — persist an edited proposal (RBAC gated); also records `case_generation_sources` with `source=chat` + LLM attribution
- `GET /api/v1/projects/{id}/llm/review-queue` — draft AI-generated cases with provenance (optional `source` / `model`, limit/offset)
- `POST /api/v1/projects/{id}/llm/review-queue/bulk` — `accept` (set `ready`, optional per-item title/steps patch) or `reject` (**delete** drafts); RBAC `create_edit_cases` / `delete_cases`
- `GET /api/v1/projects/{id}/cases/{case_id}/similar` — FTS / trigram neighbors with structured field diffs + `duplicate_warning`
- `GET /api/v1/llm/chat-tools` — tool catalog (`list_folders`, `search_cases`, `propose_test_cases`, `propose_requirements`)

### Review queue (#246)

Persisted AI drafts (requirements, diff, or chat) write a `case_generation_sources` row. **LLM attribution** uses `llm_provider` / `llm_model` / optional `llm_config_id`. The existing `provider` column remains the **git host** for the diff path (`github` / `gitlab` / …) and is left empty for requirements/chat. Reject deletes the draft (clear “discard from queue” semantics); accepted cases that later need removal use normal case delete/deprecate APIs.

### Context selection (#245)

`services::llm_context` assembles an ordered prompt from:

1. Free-text requirements  
2. Linked requirements (title / description / acceptance criteria)  
3. Existing cases (key / title / steps, capped and truncated)  
4. Automation-repo indexed files (`file_paths`, include/exclude prefixes, or BM25 `retrieve_context` when only `repo_id` is set)  
5. Uploaded project documents  

Whitespace-split approximate tokens feed a soft budget (default 8000), matching diff-preview. Auth is `llm_assist` (same as generate-cases). The Generate page exposes the same selection with a token-budget preview meter, item toggles, document upload, and per-project context presets.

## Resolution order

For chat, case generation, and automation generation (when `config_id` is omitted):

1. **Project-specific** default, then any other project config  
2. **Global** default (`project_id` null), then any other global config  
3. **Mock** — only when no configs exist  

Configured providers are never silently replaced by mock. If a real provider call fails (for example OpenRouter HTTP 429 on a free model), the API returns a clear error that includes the provider and model; the UI surfaces that error instead of falling back to mock.

Mark a config **Global (all projects)** in Admin → LLM providers to share one default across projects.

When the resolved provider is a hosted cloud vendor (anything other than `mock` / `ollama` / `openai_compatible`), the Generate, Chat, and Review UIs show a persistent disclosure of what context may leave the instance (case text, requirements, documents, attachments, etc.), linking to [user/ai.md](./user/ai.md). Admins with `manage_llm_config` also see the provider id.

## Generate page

- **Model** dropdown on “Cases from requirements”, “Cases from a PR or branch diff”, and “Automation code” (default preselected).
- **Context selection** on “Cases from requirements”: multi-select requirements, example cases, repo path include/exclude or exact paths, project documents (text/markdown), token budget, `context-preview` meter with toggles, and save/load/delete context presets.
- **Diff generation**: pick a linked GitHub / GitLab / Forgejo / Gitea repo, an open PR/MR or `base…head` branch compare, preview changed files with an approximate token budget, include/exclude paths, then generate. Saved cases store provenance in `case_generation_sources` (repo, PR number/URL, base/head refs, commit SHA, included paths, plus LLM vendor/model) and expose it on `TestCaseDetail.generation`.
- **Review queue** (API; UI follow-up): list draft AI cases, compare against similar existing cases, then bulk accept/reject.
- **Case picker** (search by key/title, folder tree, multi-select, folder select, chips). Cases page bulk action **Generate automation** opens Generate with the selection.
- **Automation repo** (Settings → Test automation repositories): connect GitHub / GitLab / Bitbucket / Forgejo / Gitea / generic HTTPS (token encrypted). Hosted providers re-index via REST archive download; generic remotes still shallow-clone. Generate-code retrieves BM25 context and returns `context_files` for preview. See [automation-repo.md](./automation-repo.md) and [Run in CI](./guides/ci-integration.md#two-way-trigger-run-in-ci).

## Chat propose / create

From a natural-language prompt the model can draft one or more **test cases** (title, description, preconditions, priority, tags, ordered steps) or **requirements** (title, description, acceptance criteria), optionally linking cases to requirements.

Placement uses retrieval over the suite / requirement-folder tree and similar items. The UI shows a **preview card** (project + folder editable, drafts editable inline, short reason) and asks *“Is this the right project and folder?”*. Nothing is written until **Create**. Ambiguous placement returns a clarifying question instead of guessing.

Models without native tool calling return a JSON envelope (`propose_cases` / `propose_requirements` / `clarify` / `answer`). Created items receive normal auto keys and are recorded in `chat_creation_events` with the user and model name.

### RBAC

| Capability | Admin | Test Architect | Test Automation Engineer | Developer | Viewer |
|------------|:-----:|:--------------:|:------------------------:|:---------:|:------:|
| Generate / chat ask (`llm_assist`) | ✓ | ✓ | ✓ | ✓ | |
| Confirm create cases | ✓ | ✓ | ✓ | | |
| Confirm create requirements | ✓ | ✓ | | | |
| Configure automation repo | ✓ | ✓ | ✓ | | |

## Secrets

API keys are encrypted at rest (AES-256-GCM). Set `VULYK_SECRETS_KEY` to a 32-byte value (base64 or hex) or a passphrase (SHA-256 derived). Plaintext keys are **never** returned by the API (`has_api_key` only).

For CI and local tests without credentials you can leave providers unconfigured — the mock adapter answers with `provider=mock` / `model=mock-1` and makes no network calls. `VULYK_LLM_MOCK=1` is retained for Compose/CI compatibility but does **not** override a saved provider config.
