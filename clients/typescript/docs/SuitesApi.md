# SuitesApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createSuite**](SuitesApi.md#createsuite) | **POST** /api/v1/projects/{project_id}/suites | Create suite |
| [**deleteSuite**](SuitesApi.md#deletesuite) | **DELETE** /api/v1/projects/{project_id}/suites/{suite_id} | Delete suite |
| [**getSuite**](SuitesApi.md#getsuite) | **GET** /api/v1/projects/{project_id}/suites/{suite_id} | Get suite |
| [**listSuitesProjectsSuites**](SuitesApi.md#listsuitesprojectssuites) | **GET** /api/v1/projects/{project_id}/suites | List suites |
| [**updateSuite**](SuitesApi.md#updatesuite) | **PUT** /api/v1/projects/{project_id}/suites/{suite_id} | Update suite |



## createSuite

> Suite createSuite(projectId, createSuite)

Create suite

### Example

```ts
import {
  Configuration,
  SuitesApi,
} from '@vulyk/client';
import type { CreateSuiteRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new SuitesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateSuite
    createSuite: ...,
  } satisfies CreateSuiteRequest;

  try {
    const data = await api.createSuite(body);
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
| **createSuite** | [CreateSuite](CreateSuite.md) |  | |

### Return type

[**Suite**](Suite.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created suite/folder |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## deleteSuite

> deleteSuite(projectId, suiteId, onNonempty)

Delete suite

### Example

```ts
import {
  Configuration,
  SuitesApi,
} from '@vulyk/client';
import type { DeleteSuiteRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new SuitesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Suite/folder id
    suiteId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | move_to_parent (default) or delete_cases (optional)
    onNonempty: onNonempty_example,
  } satisfies DeleteSuiteRequest;

  try {
    const data = await api.deleteSuite(body);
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
| **suiteId** | `string` | Suite/folder id | [Defaults to `undefined`] |
| **onNonempty** | `string` | move_to_parent (default) or delete_cases | [Optional] [Defaults to `undefined`] |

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


## getSuite

> Suite getSuite(projectId, suiteId)

Get suite

### Example

```ts
import {
  Configuration,
  SuitesApi,
} from '@vulyk/client';
import type { GetSuiteRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new SuitesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Suite/folder id
    suiteId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetSuiteRequest;

  try {
    const data = await api.getSuite(body);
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
| **suiteId** | `string` | Suite/folder id | [Defaults to `undefined`] |

### Return type

[**Suite**](Suite.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Suite |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listSuitesProjectsSuites

> Array&lt;Suite&gt; listSuitesProjectsSuites(projectId)

List suites

### Example

```ts
import {
  Configuration,
  SuitesApi,
} from '@vulyk/client';
import type { ListSuitesProjectsSuitesRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new SuitesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListSuitesProjectsSuitesRequest;

  try {
    const data = await api.listSuitesProjectsSuites(body);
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

[**Array&lt;Suite&gt;**](Suite.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | List suites/folders with recursive case_count |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateSuite

> Suite updateSuite(projectId, suiteId, updateSuite)

Update suite

### Example

```ts
import {
  Configuration,
  SuitesApi,
} from '@vulyk/client';
import type { UpdateSuiteRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new SuitesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Suite/folder id
    suiteId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateSuite
    updateSuite: ...,
  } satisfies UpdateSuiteRequest;

  try {
    const data = await api.updateSuite(body);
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
| **suiteId** | `string` | Suite/folder id | [Defaults to `undefined`] |
| **updateSuite** | [UpdateSuite](UpdateSuite.md) |  | |

### Return type

[**Suite**](Suite.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated suite/folder |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

