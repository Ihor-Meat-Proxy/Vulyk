# RunsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**abandonRun**](RunsApi.md#abandonrunoperation) | **POST** /api/v1/projects/{project_id}/runs/{run_id}/abandon | Abandon run |
| [**createResult**](RunsApi.md#createresult) | **POST** /api/v1/projects/{project_id}/runs/{run_id}/results/execute | Create result |
| [**createRun**](RunsApi.md#createrun) | **POST** /api/v1/projects/{project_id}/runs | Create run |
| [**deleteRun**](RunsApi.md#deleterun) | **DELETE** /api/v1/projects/{project_id}/runs/{run_id} | Delete run |
| [**deleteRunById**](RunsApi.md#deleterunbyid) | **DELETE** /api/v1/runs/{id} | Delete run by id |
| [**getRunById**](RunsApi.md#getrunbyid) | **GET** /api/v1/runs/{id} | Get run by id |
| [**getRunItem**](RunsApi.md#getrunitem) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id} | Get run item |
| [**getRunProjectsRuns**](RunsApi.md#getrunprojectsruns) | **GET** /api/v1/projects/{project_id}/runs/{run_id} | Get run |
| [**ingestResults**](RunsApi.md#ingestresults) | **POST** /api/v1/projects/{project_id}/runs/{run_id}/results | Ingest results |
| [**listResults**](RunsApi.md#listresults) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/results | List results |
| [**listResultsById**](RunsApi.md#listresultsbyid) | **GET** /api/v1/runs/{id}/results | List results by id |
| [**listRunItemResults**](RunsApi.md#listrunitemresults) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}/results | List run item results |
| [**listRunItems**](RunsApi.md#listrunitems) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/items | List run items |
| [**listRunResultsHistoryEndpoint**](RunsApi.md#listrunresultshistoryendpoint) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/results/history | List run results history endpoint |
| [**listRunsProjectsRuns**](RunsApi.md#listrunsprojectsruns) | **GET** /api/v1/projects/{project_id}/runs | List runs |
| [**triggerRun**](RunsApi.md#triggerrun) | **POST** /api/v1/projects/{project_id}/runs/{run_id}/trigger | Trigger run |
| [**updateRun**](RunsApi.md#updaterun) | **PUT** /api/v1/projects/{project_id}/runs/{run_id} | Update run |
| [**updateRunById**](RunsApi.md#updaterunbyid) | **PUT** /api/v1/runs/{id} | Update run by id |
| [**updateRunItem**](RunsApi.md#updaterunitem) | **PUT** /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id} | Update run item |



## abandonRun

> TestRun abandonRun(projectId, runId, abandonRunRequest)

Abandon run

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { AbandonRunOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
    // AbandonRunRequest
    abandonRunRequest: ...,
  } satisfies AbandonRunOperationRequest;

  try {
    const data = await api.abandonRun(body);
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
| **runId** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |
| **abandonRunRequest** | [AbandonRunRequest](AbandonRunRequest.md) |  | |

### Return type

[**TestRun**](TestRun.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Run marked cancelled |  -  |
| **400** | Bad request (RFC 9457 problem+json) |  -  |
| **403** | Forbidden (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## createResult

> TestResultDetail createResult(projectId, runId, createResult)

Create result

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { CreateResultRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
    // CreateResult
    createResult: ...,
  } satisfies CreateResultRequest;

  try {
    const data = await api.createResult(body);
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
| **runId** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |
| **createResult** | [CreateResult](CreateResult.md) |  | |

### Return type

[**TestResultDetail**](TestResultDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Manual execution result |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## createRun

> TestRunDetail createRun(projectId, createRun)

Create run

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { CreateRunRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateRun
    createRun: ...,
  } satisfies CreateRunRequest;

  try {
    const data = await api.createRun(body);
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
| **createRun** | [CreateRun](CreateRun.md) |  | |

### Return type

[**TestRunDetail**](TestRunDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created run |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## deleteRun

> deleteRun(projectId, runId)

Delete run

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { DeleteRunRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
  } satisfies DeleteRunRequest;

  try {
    const data = await api.deleteRun(body);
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
| **runId** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |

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


## deleteRunById

> deleteRunById(id)

Delete run by id

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { DeleteRunByIdRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string | Run UUID, display_id, or slug
    id: id_example,
  } satisfies DeleteRunByIdRequest;

  try {
    const data = await api.deleteRunById(body);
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
| **id** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |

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


## getRunById

> TestRun getRunById(id)

Get run by id

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { GetRunByIdRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string | Run UUID, display_id, or slug
    id: id_example,
  } satisfies GetRunByIdRequest;

  try {
    const data = await api.getRunById(body);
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
| **id** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |

### Return type

[**TestRun**](TestRun.md)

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


## getRunItem

> RunItemExecution getRunItem(projectId, runId, itemId)

Get run item

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { GetRunItemRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
    // string
    itemId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetRunItemRequest;

  try {
    const data = await api.getRunItem(body);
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
| **runId** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |
| **itemId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**RunItemExecution**](RunItemExecution.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Execution view |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getRunProjectsRuns

> TestRunDetail getRunProjectsRuns(projectId, runId)

Get run

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { GetRunProjectsRunsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
  } satisfies GetRunProjectsRunsRequest;

  try {
    const data = await api.getRunProjectsRuns(body);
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
| **runId** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |

### Return type

[**TestRunDetail**](TestRunDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Run detail |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## ingestResults

> Array&lt;TestResult&gt; ingestResults(projectId, runId, bulkIngestResults)

Ingest results

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { IngestResultsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
    // BulkIngestResults
    bulkIngestResults: ...,
  } satisfies IngestResultsRequest;

  try {
    const data = await api.ingestResults(body);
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
| **runId** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |
| **bulkIngestResults** | [BulkIngestResults](BulkIngestResults.md) |  | |

### Return type

[**Array&lt;TestResult&gt;**](TestResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Ingested results |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listResults

> PageTestResult listResults(projectId, runId, limit, offset, configurationId)

List results

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { ListResultsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
    // number | Page size (default 50, max 500) (optional)
    limit: 789,
    // number (optional)
    offset: 789,
    // string | Filter by run matrix cell (optional)
    configurationId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListResultsRequest;

  try {
    const data = await api.listResults(body);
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
| **runId** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |
| **limit** | `number` | Page size (default 50, max 500) | [Optional] [Defaults to `undefined`] |
| **offset** | `number` |  | [Optional] [Defaults to `undefined`] |
| **configurationId** | `string` | Filter by run matrix cell | [Optional] [Defaults to `undefined`] |

### Return type

[**PageTestResult**](PageTestResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Results |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listResultsById

> PageTestResult listResultsById(id, limit, offset)

List results by id

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { ListResultsByIdRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string | Run UUID, display_id, or slug
    id: id_example,
    // number | Page size (default 50, max 500) (optional)
    limit: 789,
    // number (optional)
    offset: 789,
  } satisfies ListResultsByIdRequest;

  try {
    const data = await api.listResultsById(body);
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
| **id** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |
| **limit** | `number` | Page size (default 50, max 500) | [Optional] [Defaults to `undefined`] |
| **offset** | `number` |  | [Optional] [Defaults to `undefined`] |

### Return type

[**PageTestResult**](PageTestResult.md)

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


## listRunItemResults

> Array&lt;TestResultHistoryItem&gt; listRunItemResults(projectId, runId, itemId)

List run item results

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { ListRunItemResultsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
    // string
    itemId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListRunItemResultsRequest;

  try {
    const data = await api.listRunItemResults(body);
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
| **runId** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |
| **itemId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**Array&lt;TestResultHistoryItem&gt;**](TestResultHistoryItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Per-case result history timeline |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listRunItems

> PageRunItemView listRunItems(projectId, runId, limit, offset)

List run items

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { ListRunItemsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
    // number | Page size (default 50, max 500) (optional)
    limit: 789,
    // number (optional)
    offset: 789,
  } satisfies ListRunItemsRequest;

  try {
    const data = await api.listRunItems(body);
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
| **runId** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |
| **limit** | `number` | Page size (default 50, max 500) | [Optional] [Defaults to `undefined`] |
| **offset** | `number` |  | [Optional] [Defaults to `undefined`] |

### Return type

[**PageRunItemView**](PageRunItemView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Run items |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listRunResultsHistoryEndpoint

> Array&lt;TestResultHistoryItem&gt; listRunResultsHistoryEndpoint(projectId, runId, caseId)

List run results history endpoint

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { ListRunResultsHistoryEndpointRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
    // string (optional)
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListRunResultsHistoryEndpointRequest;

  try {
    const data = await api.listRunResultsHistoryEndpoint(body);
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
| **runId** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |
| **caseId** | `string` |  | [Optional] [Defaults to `undefined`] |

### Return type

[**Array&lt;TestResultHistoryItem&gt;**](TestResultHistoryItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Run-level result history |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listRunsProjectsRuns

> PageTestRun listRunsProjectsRuns(projectId, status, limit, offset)

List runs

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { ListRunsProjectsRunsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string (optional)
    status: status_example,
    // number (optional)
    limit: 789,
    // number (optional)
    offset: 789,
  } satisfies ListRunsProjectsRunsRequest;

  try {
    const data = await api.listRunsProjectsRuns(body);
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
| **status** | `string` |  | [Optional] [Defaults to `undefined`] |
| **limit** | `number` |  | [Optional] [Defaults to `undefined`] |
| **offset** | `number` |  | [Optional] [Defaults to `undefined`] |

### Return type

[**PageTestRun**](PageTestRun.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Runs |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## triggerRun

> TestRun triggerRun(projectId, runId)

Trigger run

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { TriggerRunRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
  } satisfies TriggerRunRequest;

  try {
    const data = await api.triggerRun(body);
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
| **runId** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |

### Return type

[**TestRun**](TestRun.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Triggered |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateRun

> TestRunDetail updateRun(projectId, runId, updateRun)

Update run

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { UpdateRunRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
    // UpdateRun
    updateRun: ...,
  } satisfies UpdateRunRequest;

  try {
    const data = await api.updateRun(body);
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
| **runId** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |
| **updateRun** | [UpdateRun](UpdateRun.md) |  | |

### Return type

[**TestRunDetail**](TestRunDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateRunById

> TestRun updateRunById(id, updateRun)

Update run by id

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { UpdateRunByIdRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string | Run UUID, display_id, or slug
    id: id_example,
    // UpdateRun
    updateRun: ...,
  } satisfies UpdateRunByIdRequest;

  try {
    const data = await api.updateRunById(body);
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
| **id** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |
| **updateRun** | [UpdateRun](UpdateRun.md) |  | |

### Return type

[**TestRun**](TestRun.md)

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


## updateRunItem

> RunItemView updateRunItem(projectId, runId, itemId, updateRunItem)

Update run item

### Example

```ts
import {
  Configuration,
  RunsApi,
} from '@vulyk/client';
import type { UpdateRunItemRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RunsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
    // string
    itemId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateRunItem
    updateRunItem: ...,
  } satisfies UpdateRunItemRequest;

  try {
    const data = await api.updateRunItem(body);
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
| **runId** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |
| **itemId** | `string` |  | [Defaults to `undefined`] |
| **updateRunItem** | [UpdateRunItem](UpdateRunItem.md) |  | |

### Return type

[**RunItemView**](RunItemView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated item |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

