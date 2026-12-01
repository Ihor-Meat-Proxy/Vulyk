# LlmApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**askTests**](LlmApi.md#asktestsoperation) | **POST** /api/v1/projects/{project_id}/llm/ask | Ask tests |
| [**chatConfirm**](LlmApi.md#chatconfirmoperation) | **POST** /api/v1/projects/{project_id}/llm/chat/confirm | Chat confirm |
| [**chatPropose**](LlmApi.md#chatproposeoperation) | **POST** /api/v1/projects/{project_id}/llm/chat | Chat propose |
| [**createConfig**](LlmApi.md#createconfig) | **POST** /api/v1/projects/{project_id}/llm/configs | Create config |
| [**deleteConfig**](LlmApi.md#deleteconfig) | **DELETE** /api/v1/projects/{project_id}/llm/configs/{config_id} | Delete config |
| [**diffPreview**](LlmApi.md#diffpreviewoperation) | **POST** /api/v1/projects/{project_id}/llm/diff-preview | Diff preview |
| [**generateCases**](LlmApi.md#generatecasesoperation) | **POST** /api/v1/projects/{project_id}/llm/generate-cases | Generate cases |
| [**generateCasesFromDiff**](LlmApi.md#generatecasesfromdiffoperation) | **POST** /api/v1/projects/{project_id}/llm/generate-cases-from-diff | Generate cases from diff |
| [**generateCode**](LlmApi.md#generatecodeoperation) | **POST** /api/v1/projects/{project_id}/llm/generate-code | Generate code |
| [**getConfig**](LlmApi.md#getconfig) | **GET** /api/v1/projects/{project_id}/llm/configs/{config_id} | Get config |
| [**listChatTools**](LlmApi.md#listchattools) | **GET** /api/v1/llm/chat-tools | List chat tools |
| [**listConfigs**](LlmApi.md#listconfigs) | **GET** /api/v1/projects/{project_id}/llm/configs | List configs |
| [**listProviderKinds**](LlmApi.md#listproviderkinds) | **GET** /api/v1/llm/providers | List provider kinds |
| [**updateConfig**](LlmApi.md#updateconfig) | **PUT** /api/v1/projects/{project_id}/llm/configs/{config_id} | Update config |



## askTests

> AskTestsResponse askTests(projectId, askTestsRequest)

Ask tests

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { AskTestsOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new LlmApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // AskTestsRequest
    askTestsRequest: ...,
  } satisfies AskTestsOperationRequest;

  try {
    const data = await api.askTests(body);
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
| **askTestsRequest** | [AskTestsRequest](AskTestsRequest.md) |  | |

### Return type

[**AskTestsResponse**](AskTestsResponse.md)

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


## chatConfirm

> ChatConfirmResponse chatConfirm(projectId, chatConfirmRequest)

Chat confirm

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { ChatConfirmOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new LlmApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // ChatConfirmRequest
    chatConfirmRequest: ...,
  } satisfies ChatConfirmOperationRequest;

  try {
    const data = await api.chatConfirm(body);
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
| **chatConfirmRequest** | [ChatConfirmRequest](ChatConfirmRequest.md) |  | |

### Return type

[**ChatConfirmResponse**](ChatConfirmResponse.md)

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


## chatPropose

> ChatProposeResponse chatPropose(projectId, chatProposeRequest)

Chat propose

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { ChatProposeOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new LlmApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // ChatProposeRequest
    chatProposeRequest: ...,
  } satisfies ChatProposeOperationRequest;

  try {
    const data = await api.chatPropose(body);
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
| **chatProposeRequest** | [ChatProposeRequest](ChatProposeRequest.md) |  | |

### Return type

[**ChatProposeResponse**](ChatProposeResponse.md)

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


## createConfig

> LlmConfigPublic createConfig(projectId, createLlmConfig)

Create config

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { CreateConfigRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new LlmApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateLlmConfig
    createLlmConfig: ...,
  } satisfies CreateConfigRequest;

  try {
    const data = await api.createConfig(body);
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
| **createLlmConfig** | [CreateLlmConfig](CreateLlmConfig.md) |  | |

### Return type

[**LlmConfigPublic**](LlmConfigPublic.md)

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


## deleteConfig

> deleteConfig(projectId, configId)

Delete config

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { DeleteConfigRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new LlmApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Config id
    configId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteConfigRequest;

  try {
    const data = await api.deleteConfig(body);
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
| **configId** | `string` | Config id | [Defaults to `undefined`] |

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


## diffPreview

> DiffPreviewResponse diffPreview(projectId, diffPreviewRequest)

Diff preview

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { DiffPreviewOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new LlmApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // DiffPreviewRequest
    diffPreviewRequest: ...,
  } satisfies DiffPreviewOperationRequest;

  try {
    const data = await api.diffPreview(body);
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
| **diffPreviewRequest** | [DiffPreviewRequest](DiffPreviewRequest.md) |  | |

### Return type

[**DiffPreviewResponse**](DiffPreviewResponse.md)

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


## generateCases

> GenerateCasesResponse generateCases(projectId, generateCasesRequest)

Generate cases

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { GenerateCasesOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new LlmApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // GenerateCasesRequest
    generateCasesRequest: ...,
  } satisfies GenerateCasesOperationRequest;

  try {
    const data = await api.generateCases(body);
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
| **generateCasesRequest** | [GenerateCasesRequest](GenerateCasesRequest.md) |  | |

### Return type

[**GenerateCasesResponse**](GenerateCasesResponse.md)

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


## generateCasesFromDiff

> GenerateCasesFromDiffResponse generateCasesFromDiff(projectId, generateCasesFromDiffRequest)

Generate cases from diff

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { GenerateCasesFromDiffOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new LlmApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // GenerateCasesFromDiffRequest
    generateCasesFromDiffRequest: ...,
  } satisfies GenerateCasesFromDiffOperationRequest;

  try {
    const data = await api.generateCasesFromDiff(body);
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
| **generateCasesFromDiffRequest** | [GenerateCasesFromDiffRequest](GenerateCasesFromDiffRequest.md) |  | |

### Return type

[**GenerateCasesFromDiffResponse**](GenerateCasesFromDiffResponse.md)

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


## generateCode

> GenerateCodeResponse generateCode(projectId, generateCodeRequest)

Generate code

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { GenerateCodeOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new LlmApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // GenerateCodeRequest
    generateCodeRequest: ...,
  } satisfies GenerateCodeOperationRequest;

  try {
    const data = await api.generateCode(body);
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
| **generateCodeRequest** | [GenerateCodeRequest](GenerateCodeRequest.md) |  | |

### Return type

[**GenerateCodeResponse**](GenerateCodeResponse.md)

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


## getConfig

> LlmConfigPublic getConfig(projectId, configId)

Get config

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { GetConfigRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new LlmApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Config id
    configId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetConfigRequest;

  try {
    const data = await api.getConfig(body);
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
| **configId** | `string` | Config id | [Defaults to `undefined`] |

### Return type

[**LlmConfigPublic**](LlmConfigPublic.md)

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


## listChatTools

> listChatTools()

List chat tools

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { ListChatToolsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new LlmApi(config);

  try {
    const data = await api.listChatTools();
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters

This endpoint does not need any parameter.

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
| **200** | Tool / JSON-schema catalog for chat propose |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listConfigs

> Array&lt;LlmConfigPublic&gt; listConfigs(projectId)

List configs

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { ListConfigsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new LlmApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListConfigsRequest;

  try {
    const data = await api.listConfigs(body);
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

[**Array&lt;LlmConfigPublic&gt;**](LlmConfigPublic.md)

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


## listProviderKinds

> Array&lt;ProviderKindInfo&gt; listProviderKinds()

List provider kinds

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { ListProviderKindsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new LlmApi(config);

  try {
    const data = await api.listProviderKinds();
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**Array&lt;ProviderKindInfo&gt;**](ProviderKindInfo.md)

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


## updateConfig

> LlmConfigPublic updateConfig(projectId, configId, updateLlmConfig)

Update config

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { UpdateConfigRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new LlmApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Config id
    configId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateLlmConfig
    updateLlmConfig: ...,
  } satisfies UpdateConfigRequest;

  try {
    const data = await api.updateConfig(body);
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
| **configId** | `string` | Config id | [Defaults to `undefined`] |
| **updateLlmConfig** | [UpdateLlmConfig](UpdateLlmConfig.md) |  | |

### Return type

[**LlmConfigPublic**](LlmConfigPublic.md)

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

