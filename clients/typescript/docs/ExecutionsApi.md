# ExecutionsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**caseExecutions**](ExecutionsApi.md#caseexecutions) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/executions | Case executions |
| [**createCampaign**](ExecutionsApi.md#createcampaign) | **POST** /api/v1/projects/{project_id}/campaigns | Create campaign |
| [**createIteration**](ExecutionsApi.md#createiteration) | **POST** /api/v1/projects/{project_id}/campaigns/{campaign_id}/iterations | Create iteration |
| [**createIterationTop**](ExecutionsApi.md#createiterationtop) | **POST** /api/v1/projects/{project_id}/iterations | Create iteration top |
| [**deleteCampaign**](ExecutionsApi.md#deletecampaign) | **DELETE** /api/v1/projects/{project_id}/campaigns/{campaign_id} | Delete campaign |
| [**deleteIteration**](ExecutionsApi.md#deleteiteration) | **DELETE** /api/v1/projects/{project_id}/iterations/{iteration_id} | Delete iteration |
| [**deleteSuiteRun**](ExecutionsApi.md#deletesuiterun) | **DELETE** /api/v1/projects/{project_id}/suites-runs/{run_id} | Delete suite run |
| [**executionsTree**](ExecutionsApi.md#executionstree) | **GET** /api/v1/projects/{project_id}/executions/tree | Executions tree |
| [**getCampaign**](ExecutionsApi.md#getcampaign) | **GET** /api/v1/projects/{project_id}/campaigns/{campaign_id} | Get campaign |
| [**getIteration**](ExecutionsApi.md#getiteration) | **GET** /api/v1/projects/{project_id}/iterations/{iteration_id} | Get iteration |
| [**iterationDashboard**](ExecutionsApi.md#iterationdashboard) | **GET** /api/v1/projects/{project_id}/iterations/{iteration_id}/dashboard | Iteration dashboard |
| [**listCampaignIterations**](ExecutionsApi.md#listcampaigniterations) | **GET** /api/v1/projects/{project_id}/campaigns/{campaign_id}/iterations | List campaign iterations |
| [**listCampaigns**](ExecutionsApi.md#listcampaigns) | **GET** /api/v1/projects/{project_id}/campaigns | List campaigns |
| [**listIterationItems**](ExecutionsApi.md#listiterationitems) | **GET** /api/v1/projects/{project_id}/iterations/{iteration_id}/items | List iteration items |
| [**listIterations**](ExecutionsApi.md#listiterations) | **GET** /api/v1/projects/{project_id}/iterations | List iterations |
| [**listSuiteResults**](ExecutionsApi.md#listsuiteresults) | **GET** /api/v1/projects/{project_id}/suites-runs/{run_id}/results | List suite results |
| [**listSuitesProjectsIterationsSuites**](ExecutionsApi.md#listsuitesprojectsiterationssuites) | **GET** /api/v1/projects/{project_id}/iterations/{iteration_id}/suites | List suites |
| [**rerunSuite**](ExecutionsApi.md#rerunsuite) | **POST** /api/v1/projects/{project_id}/suites-runs/{run_id} | Rerun suite |
| [**updateCampaign**](ExecutionsApi.md#updatecampaign) | **PUT** /api/v1/projects/{project_id}/campaigns/{campaign_id} | Update campaign |
| [**updateIteration**](ExecutionsApi.md#updateiteration) | **PUT** /api/v1/projects/{project_id}/iterations/{iteration_id} | Update iteration |



## caseExecutions

> CaseExecutionHistoryPage caseExecutions(projectId, caseId, limit, offset)

Case executions

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { CaseExecutionsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // number | Page size (default 25, max 200) (optional)
    limit: 789,
    // number | Offset (default 0) (optional)
    offset: 789,
  } satisfies CaseExecutionsRequest;

  try {
    const data = await api.caseExecutions(body);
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
| **caseId** | `string` |  | [Defaults to `undefined`] |
| **limit** | `number` | Page size (default 25, max 200) | [Optional] [Defaults to `undefined`] |
| **offset** | `number` | Offset (default 0) | [Optional] [Defaults to `undefined`] |

### Return type

[**CaseExecutionHistoryPage**](CaseExecutionHistoryPage.md)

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


## createCampaign

> Campaign createCampaign(projectId, createCampaign)

Create campaign

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { CreateCampaignRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateCampaign
    createCampaign: ...,
  } satisfies CreateCampaignRequest;

  try {
    const data = await api.createCampaign(body);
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
| **createCampaign** | [CreateCampaign](CreateCampaign.md) |  | |

### Return type

[**Campaign**](Campaign.md)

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


## createIteration

> Iteration createIteration(projectId, campaignId, createIteration)

Create iteration

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { CreateIterationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Campaign UUID or display_id
    campaignId: campaignId_example,
    // CreateIteration
    createIteration: ...,
  } satisfies CreateIterationRequest;

  try {
    const data = await api.createIteration(body);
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
| **campaignId** | `string` | Campaign UUID or display_id | [Defaults to `undefined`] |
| **createIteration** | [CreateIteration](CreateIteration.md) |  | |

### Return type

[**Iteration**](Iteration.md)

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


## createIterationTop

> Iteration createIterationTop(projectId, createIteration)

Create iteration top

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { CreateIterationTopRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateIteration
    createIteration: ...,
  } satisfies CreateIterationTopRequest;

  try {
    const data = await api.createIterationTop(body);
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
| **createIteration** | [CreateIteration](CreateIteration.md) |  | |

### Return type

[**Iteration**](Iteration.md)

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


## deleteCampaign

> deleteCampaign(projectId, campaignId)

Delete campaign

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { DeleteCampaignRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Campaign UUID or display_id
    campaignId: campaignId_example,
  } satisfies DeleteCampaignRequest;

  try {
    const data = await api.deleteCampaign(body);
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
| **campaignId** | `string` | Campaign UUID or display_id | [Defaults to `undefined`] |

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


## deleteIteration

> deleteIteration(projectId, iterationId)

Delete iteration

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { DeleteIterationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Iteration UUID or display_id
    iterationId: iterationId_example,
  } satisfies DeleteIterationRequest;

  try {
    const data = await api.deleteIteration(body);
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
| **iterationId** | `string` | Iteration UUID or display_id | [Defaults to `undefined`] |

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


## deleteSuiteRun

> deleteSuiteRun(projectId, runId)

Delete suite run

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { DeleteSuiteRunRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
  } satisfies DeleteSuiteRunRequest;

  try {
    const data = await api.deleteSuiteRun(body);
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


## executionsTree

> Array&lt;ExecutionsTreeNode&gt; executionsTree(projectId)

Executions tree

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { ExecutionsTreeRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ExecutionsTreeRequest;

  try {
    const data = await api.executionsTree(body);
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

[**Array&lt;ExecutionsTreeNode&gt;**](ExecutionsTreeNode.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Campaign/iteration tree |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getCampaign

> Campaign getCampaign(projectId, campaignId)

Get campaign

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { GetCampaignRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Campaign UUID or display_id
    campaignId: campaignId_example,
  } satisfies GetCampaignRequest;

  try {
    const data = await api.getCampaign(body);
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
| **campaignId** | `string` | Campaign UUID or display_id | [Defaults to `undefined`] |

### Return type

[**Campaign**](Campaign.md)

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


## getIteration

> Iteration getIteration(projectId, iterationId)

Get iteration

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { GetIterationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Iteration UUID or display_id
    iterationId: iterationId_example,
  } satisfies GetIterationRequest;

  try {
    const data = await api.getIteration(body);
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
| **iterationId** | `string` | Iteration UUID or display_id | [Defaults to `undefined`] |

### Return type

[**Iteration**](Iteration.md)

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


## iterationDashboard

> IterationDashboard iterationDashboard(projectId, iterationId)

Iteration dashboard

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { IterationDashboardRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Iteration UUID or display_id
    iterationId: iterationId_example,
  } satisfies IterationDashboardRequest;

  try {
    const data = await api.iterationDashboard(body);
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
| **iterationId** | `string` | Iteration UUID or display_id | [Defaults to `undefined`] |

### Return type

[**IterationDashboard**](IterationDashboard.md)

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


## listCampaignIterations

> Array&lt;Iteration&gt; listCampaignIterations(projectId, campaignId)

List campaign iterations

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { ListCampaignIterationsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Campaign UUID or display_id
    campaignId: campaignId_example,
  } satisfies ListCampaignIterationsRequest;

  try {
    const data = await api.listCampaignIterations(body);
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
| **campaignId** | `string` | Campaign UUID or display_id | [Defaults to `undefined`] |

### Return type

[**Array&lt;Iteration&gt;**](Iteration.md)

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


## listCampaigns

> Array&lt;Campaign&gt; listCampaigns(projectId)

List campaigns

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { ListCampaignsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListCampaignsRequest;

  try {
    const data = await api.listCampaigns(body);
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

[**Array&lt;Campaign&gt;**](Campaign.md)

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


## listIterationItems

> Array&lt;IterationItemView&gt; listIterationItems(projectId, iterationId)

List iteration items

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { ListIterationItemsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Iteration UUID or display_id
    iterationId: iterationId_example,
  } satisfies ListIterationItemsRequest;

  try {
    const data = await api.listIterationItems(body);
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
| **iterationId** | `string` | Iteration UUID or display_id | [Defaults to `undefined`] |

### Return type

[**Array&lt;IterationItemView&gt;**](IterationItemView.md)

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


## listIterations

> Array&lt;Iteration&gt; listIterations(projectId)

List iterations

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { ListIterationsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListIterationsRequest;

  try {
    const data = await api.listIterations(body);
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

[**Array&lt;Iteration&gt;**](Iteration.md)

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


## listSuiteResults

> PageSuiteResultRow listSuiteResults(projectId, runId, limit, offset)

List suite results

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { ListSuiteResultsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
    // number | Page size (default 25, max 200) (optional)
    limit: 789,
    // number | Offset (default 0) (optional)
    offset: 789,
  } satisfies ListSuiteResultsRequest;

  try {
    const data = await api.listSuiteResults(body);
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
| **limit** | `number` | Page size (default 25, max 200) | [Optional] [Defaults to `undefined`] |
| **offset** | `number` | Offset (default 0) | [Optional] [Defaults to `undefined`] |

### Return type

[**PageSuiteResultRow**](PageSuiteResultRow.md)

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


## listSuitesProjectsIterationsSuites

> PageAutomatedSuite listSuitesProjectsIterationsSuites(projectId, iterationId, status, createdBy, q, limit, offset, sort)

List suites

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { ListSuitesProjectsIterationsSuitesRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Iteration UUID or display_id
    iterationId: iterationId_example,
    // string | Filter by suite status (optional)
    status: status_example,
    // string | Filter by creator (optional)
    createdBy: createdBy_example,
    // string | Search text (optional)
    q: q_example,
    // number | Page size (default 25, max 200) (optional)
    limit: 789,
    // number | Offset (default 0) (optional)
    offset: 789,
    // string | Sort key (default created_at_desc) (optional)
    sort: sort_example,
  } satisfies ListSuitesProjectsIterationsSuitesRequest;

  try {
    const data = await api.listSuitesProjectsIterationsSuites(body);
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
| **iterationId** | `string` | Iteration UUID or display_id | [Defaults to `undefined`] |
| **status** | `string` | Filter by suite status | [Optional] [Defaults to `undefined`] |
| **createdBy** | `string` | Filter by creator | [Optional] [Defaults to `undefined`] |
| **q** | `string` | Search text | [Optional] [Defaults to `undefined`] |
| **limit** | `number` | Page size (default 25, max 200) | [Optional] [Defaults to `undefined`] |
| **offset** | `number` | Offset (default 0) | [Optional] [Defaults to `undefined`] |
| **sort** | `string` | Sort key (default created_at_desc) | [Optional] [Defaults to `undefined`] |

### Return type

[**PageAutomatedSuite**](PageAutomatedSuite.md)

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


## rerunSuite

> AutomatedSuite rerunSuite(projectId, runId)

Rerun suite

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { RerunSuiteRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
  } satisfies RerunSuiteRequest;

  try {
    const data = await api.rerunSuite(body);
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

[**AutomatedSuite**](AutomatedSuite.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Rerun stub / new suite shell |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateCampaign

> Campaign updateCampaign(projectId, campaignId, updateCampaign)

Update campaign

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { UpdateCampaignRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Campaign UUID or display_id
    campaignId: campaignId_example,
    // UpdateCampaign
    updateCampaign: ...,
  } satisfies UpdateCampaignRequest;

  try {
    const data = await api.updateCampaign(body);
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
| **campaignId** | `string` | Campaign UUID or display_id | [Defaults to `undefined`] |
| **updateCampaign** | [UpdateCampaign](UpdateCampaign.md) |  | |

### Return type

[**Campaign**](Campaign.md)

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


## updateIteration

> Iteration updateIteration(projectId, iterationId, updateIteration)

Update iteration

### Example

```ts
import {
  Configuration,
  ExecutionsApi,
} from '@vulyk/client';
import type { UpdateIterationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ExecutionsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Iteration UUID or display_id
    iterationId: iterationId_example,
    // UpdateIteration
    updateIteration: ...,
  } satisfies UpdateIterationRequest;

  try {
    const data = await api.updateIteration(body);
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
| **iterationId** | `string` | Iteration UUID or display_id | [Defaults to `undefined`] |
| **updateIteration** | [UpdateIteration](UpdateIteration.md) |  | |

### Return type

[**Iteration**](Iteration.md)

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

