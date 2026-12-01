# CiApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createCiConfig**](CiApi.md#createciconfig) | **POST** /api/v1/projects/{project_id}/ci-configs | Create ci config |
| [**deleteCiConfig**](CiApi.md#deleteciconfig) | **DELETE** /api/v1/ci-configs/{id} | Delete ci config |
| [**dispatchCi**](CiApi.md#dispatchcioperation) | **POST** /api/v1/ci-configs/{id}/dispatch | Dispatch ci |
| [**getCiConfig**](CiApi.md#getciconfig) | **GET** /api/v1/ci-configs/{id} | Get ci config |
| [**getDispatch**](CiApi.md#getdispatch) | **GET** /api/v1/ci-dispatches/{id} | Get dispatch |
| [**listCiConfigs**](CiApi.md#listciconfigs) | **GET** /api/v1/projects/{project_id}/ci-configs | List ci configs |
| [**listDispatches**](CiApi.md#listdispatches) | **GET** /api/v1/projects/{project_id}/ci-dispatches | List dispatches |
| [**runInCi**](CiApi.md#runincioperation) | **POST** /api/v1/projects/{project_id}/run-in-ci | Run in ci |
| [**testCiConfig**](CiApi.md#testciconfig) | **POST** /api/v1/ci-configs/{id}/test | Test ci config |
| [**updateCiConfig**](CiApi.md#updateciconfig) | **PUT** /api/v1/ci-configs/{id} | Update ci config |



## createCiConfig

> CiConfigPublic createCiConfig(projectId, createCiConfig)

Create ci config

### Example

```ts
import {
  Configuration,
  CiApi,
} from '@vulyk/client';
import type { CreateCiConfigRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateCiConfig
    createCiConfig: ...,
  } satisfies CreateCiConfigRequest;

  try {
    const data = await api.createCiConfig(body);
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
| **createCiConfig** | [CreateCiConfig](CreateCiConfig.md) |  | |

### Return type

[**CiConfigPublic**](CiConfigPublic.md)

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


## deleteCiConfig

> deleteCiConfig(id)

Delete ci config

### Example

```ts
import {
  Configuration,
  CiApi,
} from '@vulyk/client';
import type { DeleteCiConfigRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiApi(config);

  const body = {
    // string | CI config id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteCiConfigRequest;

  try {
    const data = await api.deleteCiConfig(body);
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
| **id** | `string` | CI config id | [Defaults to `undefined`] |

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


## dispatchCi

> CiDispatch dispatchCi(id, dispatchCiRequest)

Dispatch ci

### Example

```ts
import {
  Configuration,
  CiApi,
} from '@vulyk/client';
import type { DispatchCiOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiApi(config);

  const body = {
    // string | CI config id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // DispatchCiRequest
    dispatchCiRequest: ...,
  } satisfies DispatchCiOperationRequest;

  try {
    const data = await api.dispatchCi(body);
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
| **id** | `string` | CI config id | [Defaults to `undefined`] |
| **dispatchCiRequest** | [DispatchCiRequest](DispatchCiRequest.md) |  | |

### Return type

[**CiDispatch**](CiDispatch.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Dispatch record |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getCiConfig

> CiConfigPublic getCiConfig(id)

Get ci config

### Example

```ts
import {
  Configuration,
  CiApi,
} from '@vulyk/client';
import type { GetCiConfigRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiApi(config);

  const body = {
    // string | CI config id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetCiConfigRequest;

  try {
    const data = await api.getCiConfig(body);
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
| **id** | `string` | CI config id | [Defaults to `undefined`] |

### Return type

[**CiConfigPublic**](CiConfigPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | CI config |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getDispatch

> CiDispatch getDispatch(id)

Get dispatch

### Example

```ts
import {
  Configuration,
  CiApi,
} from '@vulyk/client';
import type { GetDispatchRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiApi(config);

  const body = {
    // string | Dispatch id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetDispatchRequest;

  try {
    const data = await api.getDispatch(body);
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
| **id** | `string` | Dispatch id | [Defaults to `undefined`] |

### Return type

[**CiDispatch**](CiDispatch.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Dispatch |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listCiConfigs

> Array&lt;CiConfigPublic&gt; listCiConfigs(projectId)

List ci configs

### Example

```ts
import {
  Configuration,
  CiApi,
} from '@vulyk/client';
import type { ListCiConfigsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListCiConfigsRequest;

  try {
    const data = await api.listCiConfigs(body);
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

[**Array&lt;CiConfigPublic&gt;**](CiConfigPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | CI configs |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listDispatches

> Array&lt;CiDispatch&gt; listDispatches(projectId)

List dispatches

### Example

```ts
import {
  Configuration,
  CiApi,
} from '@vulyk/client';
import type { ListDispatchesRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListDispatchesRequest;

  try {
    const data = await api.listDispatches(body);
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

[**Array&lt;CiDispatch&gt;**](CiDispatch.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Dispatches |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## runInCi

> RunInCiResponse runInCi(projectId, runInCiRequest)

Run in ci

### Example

```ts
import {
  Configuration,
  CiApi,
} from '@vulyk/client';
import type { RunInCiOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // RunInCiRequest
    runInCiRequest: ...,
  } satisfies RunInCiOperationRequest;

  try {
    const data = await api.runInCi(body);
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
| **runInCiRequest** | [RunInCiRequest](RunInCiRequest.md) |  | |

### Return type

[**RunInCiResponse**](RunInCiResponse.md)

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


## testCiConfig

> CiConfigTestResult testCiConfig(id)

Test ci config

### Example

```ts
import {
  Configuration,
  CiApi,
} from '@vulyk/client';
import type { TestCiConfigRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiApi(config);

  const body = {
    // string | CI config id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies TestCiConfigRequest;

  try {
    const data = await api.testCiConfig(body);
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
| **id** | `string` | CI config id | [Defaults to `undefined`] |

### Return type

[**CiConfigTestResult**](CiConfigTestResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Connection probe |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateCiConfig

> CiConfigPublic updateCiConfig(id, updateCiConfig)

Update ci config

### Example

```ts
import {
  Configuration,
  CiApi,
} from '@vulyk/client';
import type { UpdateCiConfigRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CiApi(config);

  const body = {
    // string | CI config id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateCiConfig
    updateCiConfig: ...,
  } satisfies UpdateCiConfigRequest;

  try {
    const data = await api.updateCiConfig(body);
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
| **id** | `string` | CI config id | [Defaults to `undefined`] |
| **updateCiConfig** | [UpdateCiConfig](UpdateCiConfig.md) |  | |

### Return type

[**CiConfigPublic**](CiConfigPublic.md)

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

