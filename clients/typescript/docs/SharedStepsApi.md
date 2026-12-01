# SharedStepsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createSharedStep**](SharedStepsApi.md#createsharedstep) | **POST** /api/v1/projects/{project_id}/shared-steps | Create shared step |
| [**deleteSharedStep**](SharedStepsApi.md#deletesharedstep) | **DELETE** /api/v1/projects/{project_id}/shared-steps/{shared_step_id} | Delete shared step |
| [**getSharedStep**](SharedStepsApi.md#getsharedstep) | **GET** /api/v1/projects/{project_id}/shared-steps/{shared_step_id} | Get shared step |
| [**listSharedSteps**](SharedStepsApi.md#listsharedsteps) | **GET** /api/v1/projects/{project_id}/shared-steps | List shared steps |
| [**updateSharedStep**](SharedStepsApi.md#updatesharedstep) | **PUT** /api/v1/projects/{project_id}/shared-steps/{shared_step_id} | Update shared step |



## createSharedStep

> SharedStepDetail createSharedStep(projectId, createSharedStep)

Create shared step

### Example

```ts
import {
  Configuration,
  SharedStepsApi,
} from '@vulyk/client';
import type { CreateSharedStepRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new SharedStepsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateSharedStep
    createSharedStep: ...,
  } satisfies CreateSharedStepRequest;

  try {
    const data = await api.createSharedStep(body);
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
| **createSharedStep** | [CreateSharedStep](CreateSharedStep.md) |  | |

### Return type

[**SharedStepDetail**](SharedStepDetail.md)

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


## deleteSharedStep

> deleteSharedStep(projectId, sharedStepId)

Delete shared step

### Example

```ts
import {
  Configuration,
  SharedStepsApi,
} from '@vulyk/client';
import type { DeleteSharedStepRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new SharedStepsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    sharedStepId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteSharedStepRequest;

  try {
    const data = await api.deleteSharedStep(body);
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
| **sharedStepId** | `string` |  | [Defaults to `undefined`] |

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


## getSharedStep

> SharedStepDetail getSharedStep(projectId, sharedStepId)

Get shared step

### Example

```ts
import {
  Configuration,
  SharedStepsApi,
} from '@vulyk/client';
import type { GetSharedStepRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new SharedStepsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    sharedStepId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetSharedStepRequest;

  try {
    const data = await api.getSharedStep(body);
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
| **sharedStepId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**SharedStepDetail**](SharedStepDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Shared step with lines |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listSharedSteps

> Array&lt;SharedStepSummary&gt; listSharedSteps(projectId)

List shared steps

### Example

```ts
import {
  Configuration,
  SharedStepsApi,
} from '@vulyk/client';
import type { ListSharedStepsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new SharedStepsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListSharedStepsRequest;

  try {
    const data = await api.listSharedSteps(body);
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

[**Array&lt;SharedStepSummary&gt;**](SharedStepSummary.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Shared steps with usage counts |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateSharedStep

> SharedStepDetail updateSharedStep(projectId, sharedStepId, updateSharedStep)

Update shared step

### Example

```ts
import {
  Configuration,
  SharedStepsApi,
} from '@vulyk/client';
import type { UpdateSharedStepRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new SharedStepsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    sharedStepId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateSharedStep
    updateSharedStep: ...,
  } satisfies UpdateSharedStepRequest;

  try {
    const data = await api.updateSharedStep(body);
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
| **sharedStepId** | `string` |  | [Defaults to `undefined`] |
| **updateSharedStep** | [UpdateSharedStep](UpdateSharedStep.md) |  | |

### Return type

[**SharedStepDetail**](SharedStepDetail.md)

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

