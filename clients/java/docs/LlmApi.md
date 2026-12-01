# LlmApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**askTests**](LlmApi.md#askTests) | **POST** /api/v1/projects/{project_id}/llm/ask | Ask tests |
| [**bulkReviewQueue**](LlmApi.md#bulkReviewQueue) | **POST** /api/v1/projects/{project_id}/llm/review-queue/bulk | Bulk review queue |
| [**chatConfirm**](LlmApi.md#chatConfirm) | **POST** /api/v1/projects/{project_id}/llm/chat/confirm | Chat confirm |
| [**chatPropose**](LlmApi.md#chatPropose) | **POST** /api/v1/projects/{project_id}/llm/chat | Chat propose |
| [**contextPreview**](LlmApi.md#contextPreview) | **POST** /api/v1/projects/{project_id}/llm/context-preview | Context preview |
| [**createConfig**](LlmApi.md#createConfig) | **POST** /api/v1/projects/{project_id}/llm/configs | Create config |
| [**createContextPreset**](LlmApi.md#createContextPreset) | **POST** /api/v1/projects/{project_id}/llm/context-presets | Create context preset |
| [**deleteConfig**](LlmApi.md#deleteConfig) | **DELETE** /api/v1/projects/{project_id}/llm/configs/{config_id} | Delete config |
| [**deleteContextPreset**](LlmApi.md#deleteContextPreset) | **DELETE** /api/v1/projects/{project_id}/llm/context-presets/{preset_id} | Delete context preset |
| [**diffPreview**](LlmApi.md#diffPreview) | **POST** /api/v1/projects/{project_id}/llm/diff-preview | Diff preview |
| [**generateCases**](LlmApi.md#generateCases) | **POST** /api/v1/projects/{project_id}/llm/generate-cases | Generate cases |
| [**generateCasesFromDiff**](LlmApi.md#generateCasesFromDiff) | **POST** /api/v1/projects/{project_id}/llm/generate-cases-from-diff | Generate cases from diff |
| [**generateCode**](LlmApi.md#generateCode) | **POST** /api/v1/projects/{project_id}/llm/generate-code | Generate code |
| [**getConfig**](LlmApi.md#getConfig) | **GET** /api/v1/projects/{project_id}/llm/configs/{config_id} | Get config |
| [**getContextPreset**](LlmApi.md#getContextPreset) | **GET** /api/v1/projects/{project_id}/llm/context-presets/{preset_id} | Get context preset |
| [**listChatTools**](LlmApi.md#listChatTools) | **GET** /api/v1/llm/chat-tools | List chat tools |
| [**listConfigs**](LlmApi.md#listConfigs) | **GET** /api/v1/projects/{project_id}/llm/configs | List configs |
| [**listContextPresets**](LlmApi.md#listContextPresets) | **GET** /api/v1/projects/{project_id}/llm/context-presets | List context presets |
| [**listProviderKinds**](LlmApi.md#listProviderKinds) | **GET** /api/v1/llm/providers | List provider kinds |
| [**listReviewQueue**](LlmApi.md#listReviewQueue) | **GET** /api/v1/projects/{project_id}/llm/review-queue | List review queue |
| [**updateConfig**](LlmApi.md#updateConfig) | **PUT** /api/v1/projects/{project_id}/llm/configs/{config_id} | Update config |
| [**updateContextPreset**](LlmApi.md#updateContextPreset) | **PUT** /api/v1/projects/{project_id}/llm/context-presets/{preset_id} | Update context preset |


<a id="askTests"></a>
# **askTests**
> AskTestsResponse askTests(projectId, askTestsRequest)

Ask tests

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    AskTestsRequest askTestsRequest = new AskTestsRequest(); // AskTestsRequest | 
    try {
      AskTestsResponse result = apiInstance.askTests(projectId, askTestsRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#askTests");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**| Project id | |
| **askTestsRequest** | [**AskTestsRequest**](AskTestsRequest.md)|  | |

### Return type

[**AskTestsResponse**](AskTestsResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="bulkReviewQueue"></a>
# **bulkReviewQueue**
> ReviewQueueBulkResponse bulkReviewQueue(projectId, reviewQueueBulkRequest)

Bulk review queue

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    ReviewQueueBulkRequest reviewQueueBulkRequest = new ReviewQueueBulkRequest(); // ReviewQueueBulkRequest | 
    try {
      ReviewQueueBulkResponse result = apiInstance.bulkReviewQueue(projectId, reviewQueueBulkRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#bulkReviewQueue");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**| Project id | |
| **reviewQueueBulkRequest** | [**ReviewQueueBulkRequest**](ReviewQueueBulkRequest.md)|  | |

### Return type

[**ReviewQueueBulkResponse**](ReviewQueueBulkResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="chatConfirm"></a>
# **chatConfirm**
> ChatConfirmResponse chatConfirm(projectId, chatConfirmRequest)

Chat confirm

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    ChatConfirmRequest chatConfirmRequest = new ChatConfirmRequest(); // ChatConfirmRequest | 
    try {
      ChatConfirmResponse result = apiInstance.chatConfirm(projectId, chatConfirmRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#chatConfirm");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**| Project id | |
| **chatConfirmRequest** | [**ChatConfirmRequest**](ChatConfirmRequest.md)|  | |

### Return type

[**ChatConfirmResponse**](ChatConfirmResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="chatPropose"></a>
# **chatPropose**
> ChatProposeResponse chatPropose(projectId, chatProposeRequest)

Chat propose

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    ChatProposeRequest chatProposeRequest = new ChatProposeRequest(); // ChatProposeRequest | 
    try {
      ChatProposeResponse result = apiInstance.chatPropose(projectId, chatProposeRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#chatPropose");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**| Project id | |
| **chatProposeRequest** | [**ChatProposeRequest**](ChatProposeRequest.md)|  | |

### Return type

[**ChatProposeResponse**](ChatProposeResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="contextPreview"></a>
# **contextPreview**
> LlmContextPreviewResponse contextPreview(projectId, llmContextSelection)

Context preview

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    LlmContextSelection llmContextSelection = new LlmContextSelection(); // LlmContextSelection | 
    try {
      LlmContextPreviewResponse result = apiInstance.contextPreview(projectId, llmContextSelection);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#contextPreview");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**| Project id | |
| **llmContextSelection** | [**LlmContextSelection**](LlmContextSelection.md)|  | |

### Return type

[**LlmContextPreviewResponse**](LlmContextPreviewResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="createConfig"></a>
# **createConfig**
> LlmConfigPublic createConfig(projectId, createLlmConfig)

Create config

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    CreateLlmConfig createLlmConfig = new CreateLlmConfig(); // CreateLlmConfig | 
    try {
      LlmConfigPublic result = apiInstance.createConfig(projectId, createLlmConfig);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#createConfig");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**| Project id | |
| **createLlmConfig** | [**CreateLlmConfig**](CreateLlmConfig.md)|  | |

### Return type

[**LlmConfigPublic**](LlmConfigPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="createContextPreset"></a>
# **createContextPreset**
> LlmContextPreset createContextPreset(projectId, createLlmContextPreset)

Create context preset

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    CreateLlmContextPreset createLlmContextPreset = new CreateLlmContextPreset(); // CreateLlmContextPreset | 
    try {
      LlmContextPreset result = apiInstance.createContextPreset(projectId, createLlmContextPreset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#createContextPreset");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**|  | |
| **createLlmContextPreset** | [**CreateLlmContextPreset**](CreateLlmContextPreset.md)|  | |

### Return type

[**LlmContextPreset**](LlmContextPreset.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |
| **409** | Conflict (RFC 9457 problem+json) |  -  |

<a id="deleteConfig"></a>
# **deleteConfig**
> deleteConfig(projectId, configId)

Delete config

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID configId = UUID.randomUUID(); // UUID | Config id
    try {
      apiInstance.deleteConfig(projectId, configId);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#deleteConfig");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**| Project id | |
| **configId** | **UUID**| Config id | |

### Return type

null (empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: Not defined

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **204** | Deleted |  -  |

<a id="deleteContextPreset"></a>
# **deleteContextPreset**
> deleteContextPreset(projectId, presetId)

Delete context preset

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID presetId = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.deleteContextPreset(projectId, presetId);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#deleteContextPreset");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**|  | |
| **presetId** | **UUID**|  | |

### Return type

null (empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: Not defined

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **204** | Deleted |  -  |

<a id="diffPreview"></a>
# **diffPreview**
> DiffPreviewResponse diffPreview(projectId, diffPreviewRequest)

Diff preview

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    DiffPreviewRequest diffPreviewRequest = new DiffPreviewRequest(); // DiffPreviewRequest | 
    try {
      DiffPreviewResponse result = apiInstance.diffPreview(projectId, diffPreviewRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#diffPreview");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**|  | |
| **diffPreviewRequest** | [**DiffPreviewRequest**](DiffPreviewRequest.md)|  | |

### Return type

[**DiffPreviewResponse**](DiffPreviewResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="generateCases"></a>
# **generateCases**
> GenerateCasesResponse generateCases(projectId, generateCasesRequest)

Generate cases

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    GenerateCasesRequest generateCasesRequest = new GenerateCasesRequest(); // GenerateCasesRequest | 
    try {
      GenerateCasesResponse result = apiInstance.generateCases(projectId, generateCasesRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#generateCases");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**| Project id | |
| **generateCasesRequest** | [**GenerateCasesRequest**](GenerateCasesRequest.md)|  | |

### Return type

[**GenerateCasesResponse**](GenerateCasesResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="generateCasesFromDiff"></a>
# **generateCasesFromDiff**
> GenerateCasesFromDiffResponse generateCasesFromDiff(projectId, generateCasesFromDiffRequest)

Generate cases from diff

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    GenerateCasesFromDiffRequest generateCasesFromDiffRequest = new GenerateCasesFromDiffRequest(); // GenerateCasesFromDiffRequest | 
    try {
      GenerateCasesFromDiffResponse result = apiInstance.generateCasesFromDiff(projectId, generateCasesFromDiffRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#generateCasesFromDiff");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**|  | |
| **generateCasesFromDiffRequest** | [**GenerateCasesFromDiffRequest**](GenerateCasesFromDiffRequest.md)|  | |

### Return type

[**GenerateCasesFromDiffResponse**](GenerateCasesFromDiffResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="generateCode"></a>
# **generateCode**
> GenerateCodeResponse generateCode(projectId, generateCodeRequest)

Generate code

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    GenerateCodeRequest generateCodeRequest = new GenerateCodeRequest(); // GenerateCodeRequest | 
    try {
      GenerateCodeResponse result = apiInstance.generateCode(projectId, generateCodeRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#generateCode");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**| Project id | |
| **generateCodeRequest** | [**GenerateCodeRequest**](GenerateCodeRequest.md)|  | |

### Return type

[**GenerateCodeResponse**](GenerateCodeResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="getConfig"></a>
# **getConfig**
> LlmConfigPublic getConfig(projectId, configId)

Get config

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID configId = UUID.randomUUID(); // UUID | Config id
    try {
      LlmConfigPublic result = apiInstance.getConfig(projectId, configId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#getConfig");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**| Project id | |
| **configId** | **UUID**| Config id | |

### Return type

[**LlmConfigPublic**](LlmConfigPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="getContextPreset"></a>
# **getContextPreset**
> LlmContextPreset getContextPreset(projectId, presetId)

Get context preset

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID presetId = UUID.randomUUID(); // UUID | 
    try {
      LlmContextPreset result = apiInstance.getContextPreset(projectId, presetId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#getContextPreset");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**|  | |
| **presetId** | **UUID**|  | |

### Return type

[**LlmContextPreset**](LlmContextPreset.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listChatTools"></a>
# **listChatTools**
> listChatTools()

List chat tools

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    try {
      apiInstance.listChatTools();
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#listChatTools");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters
This endpoint does not need any parameter.

### Return type

null (empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: Not defined

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Tool / JSON-schema catalog for chat propose |  -  |

<a id="listConfigs"></a>
# **listConfigs**
> List&lt;LlmConfigPublic&gt; listConfigs(projectId)

List configs

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      List<LlmConfigPublic> result = apiInstance.listConfigs(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#listConfigs");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**| Project id | |

### Return type

[**List&lt;LlmConfigPublic&gt;**](LlmConfigPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listContextPresets"></a>
# **listContextPresets**
> List&lt;LlmContextPreset&gt; listContextPresets(projectId)

List context presets

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    try {
      List<LlmContextPreset> result = apiInstance.listContextPresets(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#listContextPresets");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**|  | |

### Return type

[**List&lt;LlmContextPreset&gt;**](LlmContextPreset.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listProviderKinds"></a>
# **listProviderKinds**
> List&lt;ProviderKindInfo&gt; listProviderKinds()

List provider kinds

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    try {
      List<ProviderKindInfo> result = apiInstance.listProviderKinds();
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#listProviderKinds");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters
This endpoint does not need any parameter.

### Return type

[**List&lt;ProviderKindInfo&gt;**](ProviderKindInfo.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listReviewQueue"></a>
# **listReviewQueue**
> PageReviewQueueItem listReviewQueue(projectId, source, model, limit, offset)

List review queue

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    String source = "source_example"; // String | Filter by generation source: `requirements` | `diff` | `chat` | `other`.
    String model = "model_example"; // String | Filter by exact `llm_model`.
    Long limit = 56L; // Long | 
    Long offset = 56L; // Long | 
    try {
      PageReviewQueueItem result = apiInstance.listReviewQueue(projectId, source, model, limit, offset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#listReviewQueue");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**| Project id | |
| **source** | **String**| Filter by generation source: &#x60;requirements&#x60; | &#x60;diff&#x60; | &#x60;chat&#x60; | &#x60;other&#x60;. | [optional] |
| **model** | **String**| Filter by exact &#x60;llm_model&#x60;. | [optional] |
| **limit** | **Long**|  | [optional] |
| **offset** | **Long**|  | [optional] |

### Return type

[**PageReviewQueueItem**](PageReviewQueueItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="updateConfig"></a>
# **updateConfig**
> LlmConfigPublic updateConfig(projectId, configId, updateLlmConfig)

Update config

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID configId = UUID.randomUUID(); // UUID | Config id
    UpdateLlmConfig updateLlmConfig = new UpdateLlmConfig(); // UpdateLlmConfig | 
    try {
      LlmConfigPublic result = apiInstance.updateConfig(projectId, configId, updateLlmConfig);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#updateConfig");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**| Project id | |
| **configId** | **UUID**| Config id | |
| **updateLlmConfig** | [**UpdateLlmConfig**](UpdateLlmConfig.md)|  | |

### Return type

[**LlmConfigPublic**](LlmConfigPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="updateContextPreset"></a>
# **updateContextPreset**
> LlmContextPreset updateContextPreset(projectId, presetId, updateLlmContextPreset)

Update context preset

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.LlmApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    LlmApi apiInstance = new LlmApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID presetId = UUID.randomUUID(); // UUID | 
    UpdateLlmContextPreset updateLlmContextPreset = new UpdateLlmContextPreset(); // UpdateLlmContextPreset | 
    try {
      LlmContextPreset result = apiInstance.updateContextPreset(projectId, presetId, updateLlmContextPreset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling LlmApi#updateContextPreset");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**|  | |
| **presetId** | **UUID**|  | |
| **updateLlmContextPreset** | [**UpdateLlmContextPreset**](UpdateLlmContextPreset.md)|  | |

### Return type

[**LlmContextPreset**](LlmContextPreset.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |
| **409** | Conflict (RFC 9457 problem+json) |  -  |

