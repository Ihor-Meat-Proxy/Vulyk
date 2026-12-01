# CiReportApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**closeCiRun**](CiReportApi.md#closecirunoperation) | **POST** /api/v1/projects/{project_id}/ci/runs/{run_id}/close | Close ci run |
| [**createCiToken**](CiReportApi.md#createcitoken) | **POST** /api/v1/projects/{project_id}/ci-tokens | Create ci token |
| [**getCiRun**](CiReportApi.md#getcirun) | **GET** /api/v1/projects/{project_id}/ci/runs/{run_id} | Get ci run |
| [**ingestCiRun**](CiReportApi.md#ingestcirun) | **POST** /api/v1/projects/{project_id}/ci/runs/{run_id}/ingest | Ingest ci run |
| [**listCiTokens**](CiReportApi.md#listcitokens) | **GET** /api/v1/projects/{project_id}/ci-tokens | List ci tokens |
| [**openCiRun**](CiReportApi.md#opencirunoperation) | **POST** /api/v1/projects/{project_id}/ci/runs | Open ci run |
| [**postCiResults**](CiReportApi.md#postciresults) | **POST** /api/v1/projects/{project_id}/ci/runs/{run_id}/results | Post ci results |
| [**revokeCiToken**](CiReportApi.md#revokecitoken) | **DELETE** /api/v1/projects/{project_id}/ci-tokens/{token_id} | Revoke ci token |
| [**startCiRun**](CiReportApi.md#startcirunoperation) | **POST** /api/v1/projects/{project_id}/ci/runs/{run_id}/start | Start ci run |



## closeCiRun

> TestRun closeCiRun(projectId, runId, closeCiRunRequest)

Close ci run

### Example

```ts
import {
  Configuration,
  CiReportApi,
} from '@vulyk/client';
import type { CloseCiRunOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiReportApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
    // CloseCiRunRequest
    closeCiRunRequest: ...,
  } satisfies CloseCiRunOperationRequest;

  try {
    const data = await api.closeCiRun(body);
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
| **closeCiRunRequest** | [CloseCiRunRequest](CloseCiRunRequest.md) |  | |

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


## createCiToken

> CreateProjectCiTokenResponse createCiToken(projectId, createProjectCiToken)

Create ci token

### Example

```ts
import {
  Configuration,
  CiReportApi,
} from '@vulyk/client';
import type { CreateCiTokenRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiReportApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateProjectCiToken
    createProjectCiToken: ...,
  } satisfies CreateCiTokenRequest;

  try {
    const data = await api.createCiToken(body);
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
| **createProjectCiToken** | [CreateProjectCiToken](CreateProjectCiToken.md) |  | |

### Return type

[**CreateProjectCiTokenResponse**](CreateProjectCiTokenResponse.md)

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


## getCiRun

> TestRun getCiRun(projectId, runId)

Get ci run

### Example

```ts
import {
  Configuration,
  CiReportApi,
} from '@vulyk/client';
import type { GetCiRunRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiReportApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
  } satisfies GetCiRunRequest;

  try {
    const data = await api.getCiRun(body);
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
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## ingestCiRun

> CiRunResultsResponse ingestCiRun(projectId, runId, ingestRequest)

Ingest ci run

### Example

```ts
import {
  Configuration,
  CiReportApi,
} from '@vulyk/client';
import type { IngestCiRunRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiReportApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
    // IngestRequest
    ingestRequest: ...,
  } satisfies IngestCiRunRequest;

  try {
    const data = await api.ingestCiRun(body);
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
| **ingestRequest** | [IngestRequest](IngestRequest.md) |  | |

### Return type

[**CiRunResultsResponse**](CiRunResultsResponse.md)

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


## listCiTokens

> Array&lt;ProjectCiTokenPublic&gt; listCiTokens(projectId)

List ci tokens

### Example

```ts
import {
  Configuration,
  CiReportApi,
} from '@vulyk/client';
import type { ListCiTokensRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiReportApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListCiTokensRequest;

  try {
    const data = await api.listCiTokens(body);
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

[**Array&lt;ProjectCiTokenPublic&gt;**](ProjectCiTokenPublic.md)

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


## openCiRun

> OpenCiRunResponse openCiRun(projectId, openCiRunRequest)

Open ci run

### Example

```ts
import {
  Configuration,
  CiReportApi,
} from '@vulyk/client';
import type { OpenCiRunOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiReportApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // OpenCiRunRequest
    openCiRunRequest: ...,
  } satisfies OpenCiRunOperationRequest;

  try {
    const data = await api.openCiRun(body);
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
| **openCiRunRequest** | [OpenCiRunRequest](OpenCiRunRequest.md) |  | |

### Return type

[**OpenCiRunResponse**](OpenCiRunResponse.md)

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


## postCiResults

> CiRunResultsResponse postCiResults(projectId, runId, bulkResultsRequest)

Post ci results

### Example

```ts
import {
  Configuration,
  CiReportApi,
} from '@vulyk/client';
import type { PostCiResultsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiReportApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
    // BulkResultsRequest
    bulkResultsRequest: ...,
  } satisfies PostCiResultsRequest;

  try {
    const data = await api.postCiResults(body);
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
| **bulkResultsRequest** | [BulkResultsRequest](BulkResultsRequest.md) |  | |

### Return type

[**CiRunResultsResponse**](CiRunResultsResponse.md)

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


## revokeCiToken

> revokeCiToken(projectId, tokenId)

Revoke ci token

### Example

```ts
import {
  Configuration,
  CiReportApi,
} from '@vulyk/client';
import type { RevokeCiTokenRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiReportApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    tokenId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies RevokeCiTokenRequest;

  try {
    const data = await api.revokeCiToken(body);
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
| **tokenId** | `string` |  | [Defaults to `undefined`] |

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
| **204** | Revoked |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## startCiRun

> TestRun startCiRun(projectId, runId, startCiRunRequest)

Start ci run

### Example

```ts
import {
  Configuration,
  CiReportApi,
} from '@vulyk/client';
import type { StartCiRunOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiReportApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
    // StartCiRunRequest
    startCiRunRequest: ...,
  } satisfies StartCiRunOperationRequest;

  try {
    const data = await api.startCiRun(body);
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
| **startCiRunRequest** | [StartCiRunRequest](StartCiRunRequest.md) |  | |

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

