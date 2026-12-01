# Vulyk API clients

Generated HTTP clients for the Vulyk REST API (OpenAPI 3.1 → OpenAPI Generator).

| Language | Package | Generator |
| --- | --- | --- |
| TypeScript | `@vulyk/client` | `typescript-fetch` |
| Python | `vulyk_client` | `python` (urllib3) |
| Java | `io.github.vulyk:vulyk-client` | `java` / `okhttp-gson` |

**License:** [AGPL-3.0-only](../LICENSE) (same as Vulyk). These trees are scaffolding for
local / air-gapped use — **this repository does not publish** them to npm, PyPI, or
Maven Central.

**Generated output is not committed.** Produce `clients/{typescript,python,java}`
locally or download the **`vulyk-api-clients`** artifact from the
**API clients drift** CI job (Fast CI gates). Keep generator config/templates here:

- [`openapi-generator.yaml`](openapi-generator.yaml)
- [`.openapi-generator-version`](.openapi-generator-version) (pin)
- `./scripts/generate-clients.sh` / `./scripts/check-clients-generate.sh`

**Version:** package versions track the repo root [`VERSION`](../VERSION) file
(currently regenerated as that semver).

**Generator pin:** `openapitools/openapi-generator-cli:v7.28.0` (also recorded in
[`.openapi-generator-version`](.openapi-generator-version)). Prefer Docker; without
Docker the matching CLI JAR is downloaded under `clients/.tools/` (gitignored).

Source of truth for the schema is the committed
[`docs/api/openapi.json`](../docs/api/openapi.json) (no live API required).

## Auth and base URL

- Base URL: your Vulyk origin (for example `https://vulyk.example.com`). Paths already
  include `/api/v1/...`.
- Auth: `Authorization: Bearer <token>` using a personal API token or CI token
  (`VULYK_API_TOKEN`), or a short-lived login JWT. See
  [API tokens](../docs/user/api.md).

### TypeScript

```bash
./scripts/generate-clients.sh typescript
cd clients/typescript
npm install --ignore-scripts
```

```ts
import { Configuration, ProjectsApi } from "@vulyk/client";

const config = new Configuration({
  basePath: process.env.VULYK_API_URL, // e.g. https://vulyk.example.com
  accessToken: process.env.VULYK_API_TOKEN,
});

const projects = new ProjectsApi(config);
const list = await projects.listProjects();
```

### Python

```bash
./scripts/generate-clients.sh python
cd clients/python
python3 -m pip install -e .
```

```python
import os
from vulyk_client import ApiClient, Configuration
from vulyk_client.api.projects_api import ProjectsApi

configuration = Configuration(
    host=os.environ["VULYK_API_URL"],  # e.g. https://vulyk.example.com
    access_token=os.environ["VULYK_API_TOKEN"],
)
with ApiClient(configuration) as api_client:
    projects = ProjectsApi(api_client).list_projects()
```

### Java

```bash
./scripts/generate-clients.sh java
cd clients/java
# requires Maven locally
mvn -q -DskipTests package
```

```java
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.api.ProjectsApi;
import io.github.vulyk.client.auth.HttpBearerAuth;

ApiClient client = Configuration.getDefaultApiClient();
client.setBasePath(System.getenv("VULYK_API_URL"));
HttpBearerAuth bearer = (HttpBearerAuth) client.getAuthentication("bearer_auth");
bearer.setBearerToken(System.getenv("VULYK_API_TOKEN"));
ProjectsApi api = new ProjectsApi(client);
api.listProjects();
```

## Regenerate

After changing the API / committed OpenAPI:

```bash
./scripts/generate-openapi.sh          # if ApiDoc changed
./scripts/generate-clients.sh          # all languages
./scripts/generate-clients.sh python   # one language
./scripts/check-clients-generate.sh    # CI mirror (generate + smoke)
```

Codegen applies a **deterministic preprocess**
(`scripts/openapi_codegen_preprocess.py`) so duplicate `operationId`s in the live
spec become unique (`{id}__{path_suffix}`) and a few names that collide with schema
types are renamed. The committed `docs/api/openapi.json` is not modified.

Config notes: [`openapi-generator.yaml`](openapi-generator.yaml).

## Local smoke

```bash
./scripts/check-clients-generate.sh
# or piecemeal after generate:
(cd clients/typescript && npm install --ignore-scripts && npx tsc --noEmit)
python3 -m compileall -q clients/python/vulyk_client
(cd clients/java && mvn -q -DskipTests compile)
```

## OperationId notes

A handful of ApiDoc `operationId`s are duplicated across admin vs project routes.
Generated method names use the `__{path_suffix}` form (for example
`list_runs__projects_runs` / `listRunsProjectsRuns`). Prefer calling the API class
that matches the tag (e.g. `RunsApi` vs `BackupsApi`).
