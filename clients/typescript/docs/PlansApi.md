# PlansApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createPlan**](PlansApi.md#createplan) | **POST** /api/v1/projects/{project_id}/plans | Create plan |
| [**deletePlan**](PlansApi.md#deleteplan) | **DELETE** /api/v1/projects/{project_id}/plans/{plan_id} | Delete plan |
| [**getPlan**](PlansApi.md#getplan) | **GET** /api/v1/projects/{project_id}/plans/{plan_id} | Get plan |
| [**listPlans**](PlansApi.md#listplans) | **GET** /api/v1/projects/{project_id}/plans | List plans |
| [**updatePlan**](PlansApi.md#updateplan) | **PUT** /api/v1/projects/{project_id}/plans/{plan_id} | Update plan |



## createPlan

> TestPlanDetail createPlan(projectId, createPlan)

Create plan

### Example

```ts
import {
  Configuration,
  PlansApi,
} from '@vulyk/client';
import type { CreatePlanRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new PlansApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreatePlan
    createPlan: ...,
  } satisfies CreatePlanRequest;

  try {
    const data = await api.createPlan(body);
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
| **createPlan** | [CreatePlan](CreatePlan.md) |  | |

### Return type

[**TestPlanDetail**](TestPlanDetail.md)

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


## deletePlan

> deletePlan(projectId, planId)

Delete plan

### Example

```ts
import {
  Configuration,
  PlansApi,
} from '@vulyk/client';
import type { DeletePlanRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new PlansApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    planId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeletePlanRequest;

  try {
    const data = await api.deletePlan(body);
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
| **planId** | `string` |  | [Defaults to `undefined`] |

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


## getPlan

> TestPlanDetail getPlan(projectId, planId)

Get plan

### Example

```ts
import {
  Configuration,
  PlansApi,
} from '@vulyk/client';
import type { GetPlanRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new PlansApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    planId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetPlanRequest;

  try {
    const data = await api.getPlan(body);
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
| **planId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**TestPlanDetail**](TestPlanDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Plan |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listPlans

> Array&lt;TestPlan&gt; listPlans(projectId)

List plans

### Example

```ts
import {
  Configuration,
  PlansApi,
} from '@vulyk/client';
import type { ListPlansRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new PlansApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListPlansRequest;

  try {
    const data = await api.listPlans(body);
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

[**Array&lt;TestPlan&gt;**](TestPlan.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Plans |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updatePlan

> TestPlanDetail updatePlan(projectId, planId, updatePlan)

Update plan

### Example

```ts
import {
  Configuration,
  PlansApi,
} from '@vulyk/client';
import type { UpdatePlanRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new PlansApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    planId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdatePlan
    updatePlan: ...,
  } satisfies UpdatePlanRequest;

  try {
    const data = await api.updatePlan(body);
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
| **planId** | `string` |  | [Defaults to `undefined`] |
| **updatePlan** | [UpdatePlan](UpdatePlan.md) |  | |

### Return type

[**TestPlanDetail**](TestPlanDetail.md)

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

