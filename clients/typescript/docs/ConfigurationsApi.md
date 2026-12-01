# ConfigurationsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createConfiguration**](ConfigurationsApi.md#createconfiguration) | **POST** /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations | Create configuration |
| [**createConfigurationGroup**](ConfigurationsApi.md#createconfigurationgroup) | **POST** /api/v1/projects/{project_id}/configuration-groups | Create configuration group |
| [**deleteConfiguration**](ConfigurationsApi.md#deleteconfiguration) | **DELETE** /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id} | Delete configuration |
| [**deleteConfigurationGroup**](ConfigurationsApi.md#deleteconfigurationgroup) | **DELETE** /api/v1/projects/{project_id}/configuration-groups/{group_id} | Delete configuration group |
| [**getConfiguration**](ConfigurationsApi.md#getconfiguration) | **GET** /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id} | Get configuration |
| [**getConfigurationGroup**](ConfigurationsApi.md#getconfigurationgroup) | **GET** /api/v1/projects/{project_id}/configuration-groups/{group_id} | Get configuration group |
| [**listConfigurationGroups**](ConfigurationsApi.md#listconfigurationgroups) | **GET** /api/v1/projects/{project_id}/configuration-groups | List configuration groups |
| [**listConfigurations**](ConfigurationsApi.md#listconfigurations) | **GET** /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations | List configurations |
| [**listRunConfigurations**](ConfigurationsApi.md#listrunconfigurations) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/configurations | List run configurations |
| [**updateConfiguration**](ConfigurationsApi.md#updateconfiguration) | **PUT** /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id} | Update configuration |
| [**updateConfigurationGroup**](ConfigurationsApi.md#updateconfigurationgroup) | **PUT** /api/v1/projects/{project_id}/configuration-groups/{group_id} | Update configuration group |



## createConfiguration

> ConfigurationDetail createConfiguration(projectId, groupId, createConfiguration)

Create configuration

### Example

```ts
import {
  Configuration,
  ConfigurationsApi,
} from '@vulyk/client';
import type { CreateConfigurationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ConfigurationsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    groupId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateConfiguration
    createConfiguration: ...,
  } satisfies CreateConfigurationRequest;

  try {
    const data = await api.createConfiguration(body);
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
| **groupId** | `string` |  | [Defaults to `undefined`] |
| **createConfiguration** | [CreateConfiguration](CreateConfiguration.md) |  | |

### Return type

[**ConfigurationDetail**](ConfigurationDetail.md)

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


## createConfigurationGroup

> ConfigurationGroupDetail createConfigurationGroup(projectId, createConfigurationGroup)

Create configuration group

### Example

```ts
import {
  Configuration,
  ConfigurationsApi,
} from '@vulyk/client';
import type { CreateConfigurationGroupRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ConfigurationsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateConfigurationGroup
    createConfigurationGroup: ...,
  } satisfies CreateConfigurationGroupRequest;

  try {
    const data = await api.createConfigurationGroup(body);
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
| **createConfigurationGroup** | [CreateConfigurationGroup](CreateConfigurationGroup.md) |  | |

### Return type

[**ConfigurationGroupDetail**](ConfigurationGroupDetail.md)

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


## deleteConfiguration

> deleteConfiguration(projectId, groupId, configurationId)

Delete configuration

### Example

```ts
import {
  Configuration,
  ConfigurationsApi,
} from '@vulyk/client';
import type { DeleteConfigurationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ConfigurationsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    groupId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    configurationId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteConfigurationRequest;

  try {
    const data = await api.deleteConfiguration(body);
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
| **groupId** | `string` |  | [Defaults to `undefined`] |
| **configurationId** | `string` |  | [Defaults to `undefined`] |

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


## deleteConfigurationGroup

> deleteConfigurationGroup(projectId, groupId)

Delete configuration group

### Example

```ts
import {
  Configuration,
  ConfigurationsApi,
} from '@vulyk/client';
import type { DeleteConfigurationGroupRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ConfigurationsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    groupId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteConfigurationGroupRequest;

  try {
    const data = await api.deleteConfigurationGroup(body);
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
| **groupId** | `string` |  | [Defaults to `undefined`] |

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


## getConfiguration

> ConfigurationDetail getConfiguration(projectId, groupId, configurationId)

Get configuration

### Example

```ts
import {
  Configuration,
  ConfigurationsApi,
} from '@vulyk/client';
import type { GetConfigurationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ConfigurationsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    groupId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    configurationId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetConfigurationRequest;

  try {
    const data = await api.getConfiguration(body);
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
| **groupId** | `string` |  | [Defaults to `undefined`] |
| **configurationId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**ConfigurationDetail**](ConfigurationDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Configuration with variables |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getConfigurationGroup

> ConfigurationGroupDetail getConfigurationGroup(projectId, groupId)

Get configuration group

### Example

```ts
import {
  Configuration,
  ConfigurationsApi,
} from '@vulyk/client';
import type { GetConfigurationGroupRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ConfigurationsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    groupId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetConfigurationGroupRequest;

  try {
    const data = await api.getConfigurationGroup(body);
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
| **groupId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**ConfigurationGroupDetail**](ConfigurationGroupDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Group with configurations |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listConfigurationGroups

> Array&lt;ConfigurationGroupSummary&gt; listConfigurationGroups(projectId)

List configuration groups

### Example

```ts
import {
  Configuration,
  ConfigurationsApi,
} from '@vulyk/client';
import type { ListConfigurationGroupsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ConfigurationsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListConfigurationGroupsRequest;

  try {
    const data = await api.listConfigurationGroups(body);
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

[**Array&lt;ConfigurationGroupSummary&gt;**](ConfigurationGroupSummary.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Configuration groups |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listConfigurations

> Array&lt;ConfigurationDetail&gt; listConfigurations(projectId, groupId)

List configurations

### Example

```ts
import {
  Configuration,
  ConfigurationsApi,
} from '@vulyk/client';
import type { ListConfigurationsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ConfigurationsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    groupId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListConfigurationsRequest;

  try {
    const data = await api.listConfigurations(body);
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
| **groupId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**Array&lt;ConfigurationDetail&gt;**](ConfigurationDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Configurations in group |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listRunConfigurations

> Array&lt;RunConfigurationView&gt; listRunConfigurations(projectId, runId)

List run configurations

### Example

```ts
import {
  Configuration,
  ConfigurationsApi,
} from '@vulyk/client';
import type { ListRunConfigurationsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ConfigurationsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run UUID, display_id, or slug
    runId: runId_example,
  } satisfies ListRunConfigurationsRequest;

  try {
    const data = await api.listRunConfigurations(body);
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

[**Array&lt;RunConfigurationView&gt;**](RunConfigurationView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Run matrix cells for report filters |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateConfiguration

> ConfigurationDetail updateConfiguration(projectId, groupId, configurationId, updateConfiguration)

Update configuration

### Example

```ts
import {
  Configuration,
  ConfigurationsApi,
} from '@vulyk/client';
import type { UpdateConfigurationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ConfigurationsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    groupId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    configurationId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateConfiguration
    updateConfiguration: ...,
  } satisfies UpdateConfigurationRequest;

  try {
    const data = await api.updateConfiguration(body);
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
| **groupId** | `string` |  | [Defaults to `undefined`] |
| **configurationId** | `string` |  | [Defaults to `undefined`] |
| **updateConfiguration** | [UpdateConfiguration](UpdateConfiguration.md) |  | |

### Return type

[**ConfigurationDetail**](ConfigurationDetail.md)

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


## updateConfigurationGroup

> ConfigurationGroupDetail updateConfigurationGroup(projectId, groupId, updateConfigurationGroup)

Update configuration group

### Example

```ts
import {
  Configuration,
  ConfigurationsApi,
} from '@vulyk/client';
import type { UpdateConfigurationGroupRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ConfigurationsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    groupId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateConfigurationGroup
    updateConfigurationGroup: ...,
  } satisfies UpdateConfigurationGroupRequest;

  try {
    const data = await api.updateConfigurationGroup(body);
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
| **groupId** | `string` |  | [Defaults to `undefined`] |
| **updateConfigurationGroup** | [UpdateConfigurationGroup](UpdateConfigurationGroup.md) |  | |

### Return type

[**ConfigurationGroupDetail**](ConfigurationGroupDetail.md)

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

