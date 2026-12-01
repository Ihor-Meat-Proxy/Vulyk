# AutomationRepoApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createRepo**](AutomationRepoApi.md#createrepo) | **POST** /api/v1/automation-repos | Create repo |
| [**deleteRepo**](AutomationRepoApi.md#deleterepo) | **DELETE** /api/v1/projects/{project_id}/automation-repo | Delete repo |
| [**deleteRepoById**](AutomationRepoApi.md#deleterepobyid) | **DELETE** /api/v1/automation-repos/{id} | Delete repo by id |
| [**getRepo**](AutomationRepoApi.md#getrepo) | **GET** /api/v1/projects/{project_id}/automation-repo | Get repo |
| [**getRepoById**](AutomationRepoApi.md#getrepobyid) | **GET** /api/v1/automation-repos/{id} | Get repo by id |
| [**listBranchesPreview**](AutomationRepoApi.md#listbranchespreview) | **POST** /api/v1/automation-repos/branches | List branches preview |
| [**listProjectRepos**](AutomationRepoApi.md#listprojectrepos) | **GET** /api/v1/projects/{project_id}/automation-repos | List project repos |
| [**listRepoBranches**](AutomationRepoApi.md#listrepobranches) | **GET** /api/v1/automation-repos/{id}/branches | List repo branches |
| [**listRepoPulls**](AutomationRepoApi.md#listrepopulls) | **GET** /api/v1/automation-repos/{id}/pulls | List repo pulls |
| [**listRepos**](AutomationRepoApi.md#listrepos) | **GET** /api/v1/automation-repos | List repos |
| [**reindexRepo**](AutomationRepoApi.md#reindexrepo) | **POST** /api/v1/projects/{project_id}/automation-repo/reindex | Reindex repo |
| [**reindexRepoById**](AutomationRepoApi.md#reindexrepobyid) | **POST** /api/v1/automation-repos/{id}/reindex | Reindex repo by id |
| [**setProjectDefaultRepo**](AutomationRepoApi.md#setprojectdefaultrepo) | **PUT** /api/v1/projects/{project_id}/automation-repos/default | Set project default repo |
| [**setRepoProjects**](AutomationRepoApi.md#setrepoprojects) | **PUT** /api/v1/automation-repos/{id}/projects | Set repo projects |
| [**testRepo**](AutomationRepoApi.md#testrepo) | **POST** /api/v1/projects/{project_id}/automation-repo/test | Test repo |
| [**testRepoById**](AutomationRepoApi.md#testrepobyid) | **POST** /api/v1/automation-repos/{id}/test | Test repo by id |
| [**testRepoPreview**](AutomationRepoApi.md#testrepopreview) | **POST** /api/v1/automation-repos/test | Test repo preview |
| [**updateRepo**](AutomationRepoApi.md#updaterepo) | **PATCH** /api/v1/automation-repos/{id} | Update repo |
| [**upsertRepo**](AutomationRepoApi.md#upsertrepo) | **PUT** /api/v1/projects/{project_id}/automation-repo | Upsert repo |



## createRepo

> AutomationRepoPublic createRepo(createAutomationRepo)

Create repo

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { CreateRepoRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // CreateAutomationRepo
    createAutomationRepo: ...,
  } satisfies CreateRepoRequest;

  try {
    const data = await api.createRepo(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **createAutomationRepo** | [CreateAutomationRepo](CreateAutomationRepo.md) |  | |

### Return type

[**AutomationRepoPublic**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## deleteRepo

> deleteRepo(projectId)

Delete repo

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { DeleteRepoRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteRepoRequest;

  try {
    const data = await api.deleteRepo(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` | Project id | [Defaults to `undefined`] |

### Return type

`void` (Empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **204** | Deleted |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## deleteRepoById

> deleteRepoById(id)

Delete repo by id

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { DeleteRepoByIdRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteRepoByIdRequest;

  try {
    const data = await api.deleteRepoById(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **id** | `string` |  | [Defaults to `undefined`] |

### Return type

`void` (Empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **204** | Deleted |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getRepo

> AutomationRepoPublic getRepo(projectId)

Get repo

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { GetRepoRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetRepoRequest;

  try {
    const data = await api.getRepo(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` | Project id | [Defaults to `undefined`] |

### Return type

[**AutomationRepoPublic**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Configured repo, or null when none |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getRepoById

> AutomationRepoPublic getRepoById(id)

Get repo by id

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { GetRepoByIdRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetRepoByIdRequest;

  try {
    const data = await api.getRepoById(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **id** | `string` |  | [Defaults to `undefined`] |

### Return type

[**AutomationRepoPublic**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listBranchesPreview

> AutomationRepoBranchesResponse listBranchesPreview(listBranchesBody)

List branches preview

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { ListBranchesPreviewRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // ListBranchesBody
    listBranchesBody: ...,
  } satisfies ListBranchesPreviewRequest;

  try {
    const data = await api.listBranchesPreview(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **listBranchesBody** | [ListBranchesBody](ListBranchesBody.md) |  | |

### Return type

[**AutomationRepoBranchesResponse**](AutomationRepoBranchesResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listProjectRepos

> Array&lt;AutomationRepoPublic&gt; listProjectRepos(projectId)

List project repos

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { ListProjectReposRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListProjectReposRequest;

  try {
    const data = await api.listProjectRepos(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**Array&lt;AutomationRepoPublic&gt;**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listRepoBranches

> AutomationRepoBranchesResponse listRepoBranches(id)

List repo branches

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { ListRepoBranchesRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListRepoBranchesRequest;

  try {
    const data = await api.listRepoBranches(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **id** | `string` |  | [Defaults to `undefined`] |

### Return type

[**AutomationRepoBranchesResponse**](AutomationRepoBranchesResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listRepoPulls

> Array&lt;RemotePullRequest&gt; listRepoPulls(id)

List repo pulls

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { ListRepoPullsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListRepoPullsRequest;

  try {
    const data = await api.listRepoPulls(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **id** | `string` |  | [Defaults to `undefined`] |

### Return type

[**Array&lt;RemotePullRequest&gt;**](RemotePullRequest.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listRepos

> Array&lt;AutomationRepoPublic&gt; listRepos()

List repos

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { ListReposRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  try {
    const data = await api.listRepos();
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**Array&lt;AutomationRepoPublic&gt;**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## reindexRepo

> AutomationRepoIndexResult reindexRepo(projectId)

Reindex repo

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { ReindexRepoRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ReindexRepoRequest;

  try {
    const data = await api.reindexRepo(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` | Project id | [Defaults to `undefined`] |

### Return type

[**AutomationRepoIndexResult**](AutomationRepoIndexResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## reindexRepoById

> AutomationRepoIndexResult reindexRepoById(id)

Reindex repo by id

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { ReindexRepoByIdRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ReindexRepoByIdRequest;

  try {
    const data = await api.reindexRepoById(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **id** | `string` |  | [Defaults to `undefined`] |

### Return type

[**AutomationRepoIndexResult**](AutomationRepoIndexResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## setProjectDefaultRepo

> AutomationRepoPublic setProjectDefaultRepo(projectId, setProjectDefaultRepo)

Set project default repo

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { SetProjectDefaultRepoRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // SetProjectDefaultRepo
    setProjectDefaultRepo: ...,
  } satisfies SetProjectDefaultRepoRequest;

  try {
    const data = await api.setProjectDefaultRepo(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` |  | [Defaults to `undefined`] |
| **setProjectDefaultRepo** | [SetProjectDefaultRepo](SetProjectDefaultRepo.md) |  | |

### Return type

[**AutomationRepoPublic**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## setRepoProjects

> AutomationRepoPublic setRepoProjects(id, setRepoProjects)

Set repo projects

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { SetRepoProjectsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // SetRepoProjects
    setRepoProjects: ...,
  } satisfies SetRepoProjectsRequest;

  try {
    const data = await api.setRepoProjects(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **id** | `string` |  | [Defaults to `undefined`] |
| **setRepoProjects** | [SetRepoProjects](SetRepoProjects.md) |  | |

### Return type

[**AutomationRepoPublic**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## testRepo

> AutomationRepoTestResult testRepo(projectId)

Test repo

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { TestRepoRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies TestRepoRequest;

  try {
    const data = await api.testRepo(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` | Project id | [Defaults to `undefined`] |

### Return type

[**AutomationRepoTestResult**](AutomationRepoTestResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## testRepoById

> AutomationRepoTestResult testRepoById(id)

Test repo by id

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { TestRepoByIdRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies TestRepoByIdRequest;

  try {
    const data = await api.testRepoById(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **id** | `string` |  | [Defaults to `undefined`] |

### Return type

[**AutomationRepoTestResult**](AutomationRepoTestResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## testRepoPreview

> AutomationRepoTestResult testRepoPreview(testAutomationRepoBody)

Test repo preview

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { TestRepoPreviewRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // TestAutomationRepoBody
    testAutomationRepoBody: ...,
  } satisfies TestRepoPreviewRequest;

  try {
    const data = await api.testRepoPreview(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **testAutomationRepoBody** | [TestAutomationRepoBody](TestAutomationRepoBody.md) |  | |

### Return type

[**AutomationRepoTestResult**](AutomationRepoTestResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateRepo

> AutomationRepoPublic updateRepo(id, updateAutomationRepo)

Update repo

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { UpdateRepoRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateAutomationRepo
    updateAutomationRepo: ...,
  } satisfies UpdateRepoRequest;

  try {
    const data = await api.updateRepo(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **id** | `string` |  | [Defaults to `undefined`] |
| **updateAutomationRepo** | [UpdateAutomationRepo](UpdateAutomationRepo.md) |  | |

### Return type

[**AutomationRepoPublic**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## upsertRepo

> AutomationRepoPublic upsertRepo(projectId, upsertAutomationRepo)

Upsert repo

### Example

```ts
import {
  Configuration,
  AutomationRepoApi,
} from '@vulyk/client';
import type { UpsertRepoRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AutomationRepoApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpsertAutomationRepo
    upsertAutomationRepo: ...,
  } satisfies UpsertRepoRequest;

  try {
    const data = await api.upsertRepo(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` | Project id | [Defaults to `undefined`] |
| **upsertAutomationRepo** | [UpsertAutomationRepo](UpsertAutomationRepo.md) |  | |

### Return type

[**AutomationRepoPublic**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

