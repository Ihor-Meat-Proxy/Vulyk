# DatasetsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**bindCaseDataset**](DatasetsApi.md#bindcasedataset) | **PUT** /api/v1/projects/{project_id}/cases/{case_id}/dataset | Bind case dataset |
| [**createDataset**](DatasetsApi.md#createdataset) | **POST** /api/v1/projects/{project_id}/datasets | Create dataset |
| [**deleteDataset**](DatasetsApi.md#deletedataset) | **DELETE** /api/v1/projects/{project_id}/datasets/{dataset_id} | Delete dataset |
| [**getCaseDataset**](DatasetsApi.md#getcasedataset) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/dataset | Get case dataset |
| [**getDataset**](DatasetsApi.md#getdataset) | **GET** /api/v1/projects/{project_id}/datasets/{dataset_id} | Get dataset |
| [**listDatasets**](DatasetsApi.md#listdatasets) | **GET** /api/v1/projects/{project_id}/datasets | List datasets |
| [**unbindCaseDataset**](DatasetsApi.md#unbindcasedataset) | **DELETE** /api/v1/projects/{project_id}/cases/{case_id}/dataset | Unbind case dataset |
| [**updateDataset**](DatasetsApi.md#updatedataset) | **PUT** /api/v1/projects/{project_id}/datasets/{dataset_id} | Update dataset |



## bindCaseDataset

> CaseDatasetBinding bindCaseDataset(projectId, caseId, bindCaseDataset)

Bind case dataset

### Example

```ts
import {
  Configuration,
  DatasetsApi,
} from '@vulyk/client';
import type { BindCaseDatasetRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new DatasetsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // BindCaseDataset
    bindCaseDataset: ...,
  } satisfies BindCaseDatasetRequest;

  try {
    const data = await api.bindCaseDataset(body);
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
| **bindCaseDataset** | [BindCaseDataset](BindCaseDataset.md) |  | |

### Return type

[**CaseDatasetBinding**](CaseDatasetBinding.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Bound |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## createDataset

> DatasetDetail createDataset(projectId, createDataset)

Create dataset

### Example

```ts
import {
  Configuration,
  DatasetsApi,
} from '@vulyk/client';
import type { CreateDatasetRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new DatasetsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateDataset
    createDataset: ...,
  } satisfies CreateDatasetRequest;

  try {
    const data = await api.createDataset(body);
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
| **createDataset** | [CreateDataset](CreateDataset.md) |  | |

### Return type

[**DatasetDetail**](DatasetDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created |  -  |
| **409** | Conflict (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## deleteDataset

> deleteDataset(projectId, datasetId)

Delete dataset

### Example

```ts
import {
  Configuration,
  DatasetsApi,
} from '@vulyk/client';
import type { DeleteDatasetRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new DatasetsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    datasetId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteDatasetRequest;

  try {
    const data = await api.deleteDataset(body);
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
| **datasetId** | `string` |  | [Defaults to `undefined`] |

### Return type

`void` (Empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **204** | Deleted |  -  |
| **409** | Conflict (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getCaseDataset

> CaseDatasetBinding getCaseDataset(projectId, caseId)

Get case dataset

### Example

```ts
import {
  Configuration,
  DatasetsApi,
} from '@vulyk/client';
import type { GetCaseDatasetRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new DatasetsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetCaseDatasetRequest;

  try {
    const data = await api.getCaseDataset(body);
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

### Return type

[**CaseDatasetBinding**](CaseDatasetBinding.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Case dataset binding |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getDataset

> DatasetDetail getDataset(projectId, datasetId)

Get dataset

### Example

```ts
import {
  Configuration,
  DatasetsApi,
} from '@vulyk/client';
import type { GetDatasetRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new DatasetsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    datasetId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetDatasetRequest;

  try {
    const data = await api.getDataset(body);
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
| **datasetId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**DatasetDetail**](DatasetDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Dataset with parameters and rows |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listDatasets

> Array&lt;DatasetSummary&gt; listDatasets(projectId)

List datasets

### Example

```ts
import {
  Configuration,
  DatasetsApi,
} from '@vulyk/client';
import type { ListDatasetsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new DatasetsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListDatasetsRequest;

  try {
    const data = await api.listDatasets(body);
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

[**Array&lt;DatasetSummary&gt;**](DatasetSummary.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Datasets with usage counts |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## unbindCaseDataset

> unbindCaseDataset(projectId, caseId)

Unbind case dataset

### Example

```ts
import {
  Configuration,
  DatasetsApi,
} from '@vulyk/client';
import type { UnbindCaseDatasetRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new DatasetsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies UnbindCaseDatasetRequest;

  try {
    const data = await api.unbindCaseDataset(body);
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
| **204** | Unbound |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateDataset

> DatasetDetail updateDataset(projectId, datasetId, updateDataset)

Update dataset

### Example

```ts
import {
  Configuration,
  DatasetsApi,
} from '@vulyk/client';
import type { UpdateDatasetRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new DatasetsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    datasetId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateDataset
    updateDataset: ...,
  } satisfies UpdateDatasetRequest;

  try {
    const data = await api.updateDataset(body);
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
| **datasetId** | `string` |  | [Defaults to `undefined`] |
| **updateDataset** | [UpdateDataset](UpdateDataset.md) |  | |

### Return type

[**DatasetDetail**](DatasetDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated |  -  |
| **409** | Conflict (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

