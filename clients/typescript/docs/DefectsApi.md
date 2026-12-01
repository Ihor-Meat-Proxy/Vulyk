# DefectsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createDefect**](DefectsApi.md#createdefectoperation) | **POST** /api/v1/projects/{project_id}/defects | Create defect |
| [**getDefect**](DefectsApi.md#getdefect) | **GET** /api/v1/projects/{project_id}/defects/{defect_id} | Get defect |
| [**linkDefect**](DefectsApi.md#linkdefectoperation) | **POST** /api/v1/projects/{project_id}/defects:link | Link defect |
| [**listDefects**](DefectsApi.md#listdefects) | **GET** /api/v1/projects/{project_id}/defects | List defects |
| [**updateDefect**](DefectsApi.md#updatedefectoperation) | **PUT** /api/v1/projects/{project_id}/defects/{defect_id} | Update defect |



## createDefect

> DefectView createDefect(projectId, createDefectRequest)

Create defect

### Example

```ts
import {
  Configuration,
  DefectsApi,
} from '@vulyk/client';
import type { CreateDefectOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new DefectsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateDefectRequest
    createDefectRequest: ...,
  } satisfies CreateDefectOperationRequest;

  try {
    const data = await api.createDefect(body);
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
| **createDefectRequest** | [CreateDefectRequest](CreateDefectRequest.md) |  | |

### Return type

[**DefectView**](DefectView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getDefect

> DefectView getDefect(projectId, defectId)

Get defect

### Example

```ts
import {
  Configuration,
  DefectsApi,
} from '@vulyk/client';
import type { GetDefectRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new DefectsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    defectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetDefectRequest;

  try {
    const data = await api.getDefect(body);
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
| **defectId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**DefectView**](DefectView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Defect |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## linkDefect

> DefectView linkDefect(projectId, linkDefectRequest)

Link defect

### Example

```ts
import {
  Configuration,
  DefectsApi,
} from '@vulyk/client';
import type { LinkDefectOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new DefectsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // LinkDefectRequest
    linkDefectRequest: ...,
  } satisfies LinkDefectOperationRequest;

  try {
    const data = await api.linkDefect(body);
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
| **linkDefectRequest** | [LinkDefectRequest](LinkDefectRequest.md) |  | |

### Return type

[**DefectView**](DefectView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Linked |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listDefects

> Array&lt;DefectView&gt; listDefects(projectId, status, caseId, resultId, integrationId, q, limit, offset)

List defects

### Example

```ts
import {
  Configuration,
  DefectsApi,
} from '@vulyk/client';
import type { ListDefectsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new DefectsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string (optional)
    status: status_example,
    // string (optional)
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string (optional)
    resultId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string (optional)
    integrationId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string (optional)
    q: q_example,
    // number (optional)
    limit: 789,
    // number (optional)
    offset: 789,
  } satisfies ListDefectsRequest;

  try {
    const data = await api.listDefects(body);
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
| **caseId** | `string` |  | [Optional] [Defaults to `undefined`] |
| **resultId** | `string` |  | [Optional] [Defaults to `undefined`] |
| **integrationId** | `string` |  | [Optional] [Defaults to `undefined`] |
| **q** | `string` |  | [Optional] [Defaults to `undefined`] |
| **limit** | `number` |  | [Optional] [Defaults to `undefined`] |
| **offset** | `number` |  | [Optional] [Defaults to `undefined`] |

### Return type

[**Array&lt;DefectView&gt;**](DefectView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Defects |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateDefect

> DefectView updateDefect(projectId, defectId, updateDefectRequest)

Update defect

### Example

```ts
import {
  Configuration,
  DefectsApi,
} from '@vulyk/client';
import type { UpdateDefectOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new DefectsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    defectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateDefectRequest
    updateDefectRequest: ...,
  } satisfies UpdateDefectOperationRequest;

  try {
    const data = await api.updateDefect(body);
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
| **defectId** | `string` |  | [Defaults to `undefined`] |
| **updateDefectRequest** | [UpdateDefectRequest](UpdateDefectRequest.md) |  | |

### Return type

[**DefectView**](DefectView.md)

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

