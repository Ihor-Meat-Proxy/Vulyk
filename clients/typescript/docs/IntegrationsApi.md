# IntegrationsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createDefect**](IntegrationsApi.md#createdefectoperation) | **POST** /api/v1/projects/{project_id}/defects | Create defect |
| [**createIntegrationProjectsIntegrations**](IntegrationsApi.md#createintegrationprojectsintegrations) | **POST** /api/v1/projects/{project_id}/integrations | Create integration |
| [**deleteIntegrationProjectsIntegrations**](IntegrationsApi.md#deleteintegrationprojectsintegrations) | **DELETE** /api/v1/projects/{project_id}/integrations/{id} | Delete integration |
| [**getIntegration**](IntegrationsApi.md#getintegration) | **GET** /api/v1/projects/{project_id}/integrations/{id} | Get integration |
| [**importRemoteRequirements**](IntegrationsApi.md#importremoterequirements) | **POST** /api/v1/projects/{project_id}/integrations/{id}/requirements:import | Import remote requirements |
| [**listDefects**](IntegrationsApi.md#listdefects) | **GET** /api/v1/projects/{project_id}/defects | List defects |
| [**listIntegrationsProjectsIntegrations**](IntegrationsApi.md#listintegrationsprojectsintegrations) | **GET** /api/v1/projects/{project_id}/integrations | List integrations |
| [**searchRemoteRequirements**](IntegrationsApi.md#searchremoterequirements) | **GET** /api/v1/projects/{project_id}/integrations/{id}/requirements:search | Search remote requirements |
| [**updateIntegration**](IntegrationsApi.md#updateintegration) | **PUT** /api/v1/projects/{project_id}/integrations/{id} | Update integration |



## createDefect

> Defect createDefect(projectId, createDefectRequest)

Create defect

### Example

```ts
import {
  Configuration,
  IntegrationsApi,
} from '@vulyk/client';
import type { CreateDefectOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new IntegrationsApi(config);

  const body = {
    // string | Project id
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
| **projectId** | `string` | Project id | [Defaults to `undefined`] |
| **createDefectRequest** | [CreateDefectRequest](CreateDefectRequest.md) |  | |

### Return type

[**Defect**](Defect.md)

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


## createIntegrationProjectsIntegrations

> IntegrationPublic createIntegrationProjectsIntegrations(projectId, createIntegration)

Create integration

### Example

```ts
import {
  Configuration,
  IntegrationsApi,
} from '@vulyk/client';
import type { CreateIntegrationProjectsIntegrationsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new IntegrationsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateIntegration
    createIntegration: ...,
  } satisfies CreateIntegrationProjectsIntegrationsRequest;

  try {
    const data = await api.createIntegrationProjectsIntegrations(body);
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
| **createIntegration** | [CreateIntegration](CreateIntegration.md) |  | |

### Return type

[**IntegrationPublic**](IntegrationPublic.md)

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


## deleteIntegrationProjectsIntegrations

> deleteIntegrationProjectsIntegrations(projectId, id)

Delete integration

### Example

```ts
import {
  Configuration,
  IntegrationsApi,
} from '@vulyk/client';
import type { DeleteIntegrationProjectsIntegrationsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new IntegrationsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Integration id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteIntegrationProjectsIntegrationsRequest;

  try {
    const data = await api.deleteIntegrationProjectsIntegrations(body);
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
| **id** | `string` | Integration id | [Defaults to `undefined`] |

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


## getIntegration

> IntegrationPublic getIntegration(projectId, id)

Get integration

### Example

```ts
import {
  Configuration,
  IntegrationsApi,
} from '@vulyk/client';
import type { GetIntegrationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new IntegrationsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Integration id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetIntegrationRequest;

  try {
    const data = await api.getIntegration(body);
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
| **id** | `string` | Integration id | [Defaults to `undefined`] |

### Return type

[**IntegrationPublic**](IntegrationPublic.md)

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


## importRemoteRequirements

> Array&lt;Requirement&gt; importRemoteRequirements(projectId, id)

Import remote requirements

### Example

```ts
import {
  Configuration,
  IntegrationsApi,
} from '@vulyk/client';
import type { ImportRemoteRequirementsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new IntegrationsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Integration id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ImportRemoteRequirementsRequest;

  try {
    const data = await api.importRemoteRequirements(body);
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
| **id** | `string` | Integration id | [Defaults to `undefined`] |

### Return type

[**Array&lt;Requirement&gt;**](Requirement.md)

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


## listDefects

> Array&lt;Defect&gt; listDefects(projectId)

List defects

### Example

```ts
import {
  Configuration,
  IntegrationsApi,
} from '@vulyk/client';
import type { ListDefectsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new IntegrationsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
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
| **projectId** | `string` | Project id | [Defaults to `undefined`] |

### Return type

[**Array&lt;Defect&gt;**](Defect.md)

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


## listIntegrationsProjectsIntegrations

> Array&lt;IntegrationPublic&gt; listIntegrationsProjectsIntegrations(projectId)

List integrations

### Example

```ts
import {
  Configuration,
  IntegrationsApi,
} from '@vulyk/client';
import type { ListIntegrationsProjectsIntegrationsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new IntegrationsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListIntegrationsProjectsIntegrationsRequest;

  try {
    const data = await api.listIntegrationsProjectsIntegrations(body);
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

[**Array&lt;IntegrationPublic&gt;**](IntegrationPublic.md)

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


## searchRemoteRequirements

> searchRemoteRequirements(projectId, id, q)

Search remote requirements

### Example

```ts
import {
  Configuration,
  IntegrationsApi,
} from '@vulyk/client';
import type { SearchRemoteRequirementsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new IntegrationsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Integration id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Search query (optional)
    q: q_example,
  } satisfies SearchRemoteRequirementsRequest;

  try {
    const data = await api.searchRemoteRequirements(body);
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
| **id** | `string` | Integration id | [Defaults to `undefined`] |
| **q** | `string` | Search query | [Optional] [Defaults to `undefined`] |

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
| **200** | Remote requirements |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateIntegration

> IntegrationPublic updateIntegration(projectId, id, updateIntegration)

Update integration

### Example

```ts
import {
  Configuration,
  IntegrationsApi,
} from '@vulyk/client';
import type { UpdateIntegrationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new IntegrationsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Integration id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateIntegration
    updateIntegration: ...,
  } satisfies UpdateIntegrationRequest;

  try {
    const data = await api.updateIntegration(body);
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
| **id** | `string` | Integration id | [Defaults to `undefined`] |
| **updateIntegration** | [UpdateIntegration](UpdateIntegration.md) |  | |

### Return type

[**IntegrationPublic**](IntegrationPublic.md)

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

