# LlmApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**askTests**](LlmApi.md#asktestsoperation) | **POST** /api/v1/projects/{project_id}/llm/ask | Ask tests |
| [**bulkReviewQueue**](LlmApi.md#bulkreviewqueue) | **POST** /api/v1/projects/{project_id}/llm/review-queue/bulk | Bulk review queue |
| [**chatConfirm**](LlmApi.md#chatconfirmoperation) | **POST** /api/v1/projects/{project_id}/llm/chat/confirm | Chat confirm |
| [**chatPropose**](LlmApi.md#chatproposeoperation) | **POST** /api/v1/projects/{project_id}/llm/chat | Chat propose |
| [**contextPreview**](LlmApi.md#contextpreview) | **POST** /api/v1/projects/{project_id}/llm/context-preview | Context preview |
| [**createConfig**](LlmApi.md#createconfig) | **POST** /api/v1/projects/{project_id}/llm/configs | Create config |
| [**createContextPreset**](LlmApi.md#createcontextpreset) | **POST** /api/v1/projects/{project_id}/llm/context-presets | Create context preset |
| [**deleteConfig**](LlmApi.md#deleteconfig) | **DELETE** /api/v1/projects/{project_id}/llm/configs/{config_id} | Delete config |
| [**deleteContextPreset**](LlmApi.md#deletecontextpreset) | **DELETE** /api/v1/projects/{project_id}/llm/context-presets/{preset_id} | Delete context preset |
| [**diffPreview**](LlmApi.md#diffpreviewoperation) | **POST** /api/v1/projects/{project_id}/llm/diff-preview | Diff preview |
| [**generateCases**](LlmApi.md#generatecasesoperation) | **POST** /api/v1/projects/{project_id}/llm/generate-cases | Generate cases |
| [**generateCasesFromDiff**](LlmApi.md#generatecasesfromdiffoperation) | **POST** /api/v1/projects/{project_id}/llm/generate-cases-from-diff | Generate cases from diff |
| [**generateCode**](LlmApi.md#generatecodeoperation) | **POST** /api/v1/projects/{project_id}/llm/generate-code | Generate code |
| [**getConfig**](LlmApi.md#getconfig) | **GET** /api/v1/projects/{project_id}/llm/configs/{config_id} | Get config |
| [**getContextPreset**](LlmApi.md#getcontextpreset) | **GET** /api/v1/projects/{project_id}/llm/context-presets/{preset_id} | Get context preset |
| [**listChatTools**](LlmApi.md#listchattools) | **GET** /api/v1/llm/chat-tools | List chat tools |
| [**listConfigs**](LlmApi.md#listconfigs) | **GET** /api/v1/projects/{project_id}/llm/configs | List configs |
| [**listContextPresets**](LlmApi.md#listcontextpresets) | **GET** /api/v1/projects/{project_id}/llm/context-presets | List context presets |
| [**listProviderKinds**](LlmApi.md#listproviderkinds) | **GET** /api/v1/llm/providers | List provider kinds |
| [**listReviewQueue**](LlmApi.md#listreviewqueue) | **GET** /api/v1/projects/{project_id}/llm/review-queue | List review queue |
| [**updateConfig**](LlmApi.md#updateconfig) | **PUT** /api/v1/projects/{project_id}/llm/configs/{config_id} | Update config |
| [**updateContextPreset**](LlmApi.md#updatecontextpreset) | **PUT** /api/v1/projects/{project_id}/llm/context-presets/{preset_id} | Update context preset |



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


## bulkReviewQueue

> ReviewQueueBulkResponse bulkReviewQueue(projectId, reviewQueueBulkRequest)

Bulk review queue

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { BulkReviewQueueRequest } from '@vulyk/client';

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
    // ReviewQueueBulkRequest
    reviewQueueBulkRequest: ...,
  } satisfies BulkReviewQueueRequest;

  try {
    const data = await api.bulkReviewQueue(body);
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
| **reviewQueueBulkRequest** | [ReviewQueueBulkRequest](ReviewQueueBulkRequest.md) |  | |

### Return type

[**ReviewQueueBulkResponse**](ReviewQueueBulkResponse.md)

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


## contextPreview

> LlmContextPreviewResponse contextPreview(projectId, llmContextSelection)

Context preview

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { ContextPreviewRequest } from '@vulyk/client';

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
    // LlmContextSelection
    llmContextSelection: ...,
  } satisfies ContextPreviewRequest;

  try {
    const data = await api.contextPreview(body);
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
| **llmContextSelection** | [LlmContextSelection](LlmContextSelection.md) |  | |

### Return type

[**LlmContextPreviewResponse**](LlmContextPreviewResponse.md)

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


## createContextPreset

> LlmContextPreset createContextPreset(projectId, createLlmContextPreset)

Create context preset

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { CreateContextPresetRequest } from '@vulyk/client';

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
    // CreateLlmContextPreset
    createLlmContextPreset: ...,
  } satisfies CreateContextPresetRequest;

  try {
    const data = await api.createContextPreset(body);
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
| **createLlmContextPreset** | [CreateLlmContextPreset](CreateLlmContextPreset.md) |  | |

### Return type

[**LlmContextPreset**](LlmContextPreset.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |
| **409** | Conflict (RFC 9457 problem+json) |  -  |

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


## deleteContextPreset

> deleteContextPreset(projectId, presetId)

Delete context preset

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { DeleteContextPresetRequest } from '@vulyk/client';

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
    // string
    presetId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteContextPresetRequest;

  try {
    const data = await api.deleteContextPreset(body);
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
| **presetId** | `string` |  | [Defaults to `undefined`] |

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


## getContextPreset

> LlmContextPreset getContextPreset(projectId, presetId)

Get context preset

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { GetContextPresetRequest } from '@vulyk/client';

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
    // string
    presetId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetContextPresetRequest;

  try {
    const data = await api.getContextPreset(body);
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
| **presetId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**LlmContextPreset**](LlmContextPreset.md)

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


## listContextPresets

> Array&lt;LlmContextPreset&gt; listContextPresets(projectId)

List context presets

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { ListContextPresetsRequest } from '@vulyk/client';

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
  } satisfies ListContextPresetsRequest;

  try {
    const data = await api.listContextPresets(body);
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

[**Array&lt;LlmContextPreset&gt;**](LlmContextPreset.md)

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


## listReviewQueue

> PageReviewQueueItem listReviewQueue(projectId, source, model, limit, offset)

List review queue

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { ListReviewQueueRequest } from '@vulyk/client';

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
    // string | Filter by generation source: `requirements` | `diff` | `chat` | `other`. (optional)
    source: source_example,
    // string | Filter by exact `llm_model`. (optional)
    model: model_example,
    // number (optional)
    limit: 789,
    // number (optional)
    offset: 789,
  } satisfies ListReviewQueueRequest;

  try {
    const data = await api.listReviewQueue(body);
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
| **source** | `string` | Filter by generation source: &#x60;requirements&#x60; | &#x60;diff&#x60; | &#x60;chat&#x60; | &#x60;other&#x60;. | [Optional] [Defaults to `undefined`] |
| **model** | `string` | Filter by exact &#x60;llm_model&#x60;. | [Optional] [Defaults to `undefined`] |
| **limit** | `number` |  | [Optional] [Defaults to `undefined`] |
| **offset** | `number` |  | [Optional] [Defaults to `undefined`] |

### Return type

[**PageReviewQueueItem**](PageReviewQueueItem.md)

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


## updateContextPreset

> LlmContextPreset updateContextPreset(projectId, presetId, updateLlmContextPreset)

Update context preset

### Example

```ts
import {
  Configuration,
  LlmApi,
} from '@vulyk/client';
import type { UpdateContextPresetRequest } from '@vulyk/client';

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
    // string
    presetId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateLlmContextPreset
    updateLlmContextPreset: ...,
  } satisfies UpdateContextPresetRequest;

  try {
    const data = await api.updateContextPreset(body);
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
| **presetId** | `string` |  | [Defaults to `undefined`] |
| **updateLlmContextPreset** | [UpdateLlmContextPreset](UpdateLlmContextPreset.md) |  | |

### Return type

[**LlmContextPreset**](LlmContextPreset.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |
| **409** | Conflict (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

