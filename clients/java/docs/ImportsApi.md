# ImportsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**listImporters**](ImportsApi.md#listImporters) | **GET** /api/v1/importers | List importers |
| [**previewImport**](ImportsApi.md#previewImport) | **POST** /api/v1/projects/{project_id}/imports:preview | Preview import |
| [**runImport**](ImportsApi.md#runImport) | **POST** /api/v1/projects/{project_id}/imports | Run import |


<a id="listImporters"></a>
# **listImporters**
> List&lt;ImporterInfo&gt; listImporters()

List importers

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ImportsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");

    ImportsApi apiInstance = new ImportsApi(defaultClient);
    try {
      List<ImporterInfo> result = apiInstance.listImporters();
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ImportsApi#listImporters");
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

[**List&lt;ImporterInfo&gt;**](ImporterInfo.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="previewImport"></a>
# **previewImport**
> ImportPreview previewImport(projectId, importPreviewRequest)

Preview import

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ImportsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ImportsApi apiInstance = new ImportsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    ImportPreviewRequest importPreviewRequest = new ImportPreviewRequest(); // ImportPreviewRequest | 
    try {
      ImportPreview result = apiInstance.previewImport(projectId, importPreviewRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ImportsApi#previewImport");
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
| **importPreviewRequest** | [**ImportPreviewRequest**](ImportPreviewRequest.md)|  | |

### Return type

[**ImportPreview**](ImportPreview.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="runImport"></a>
# **runImport**
> runImport(projectId, importRunRequest)

Run import

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ImportsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ImportsApi apiInstance = new ImportsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    ImportRunRequest importRunRequest = new ImportRunRequest(); // ImportRunRequest | 
    try {
      apiInstance.runImport(projectId, importRunRequest);
    } catch (ApiException e) {
      System.err.println("Exception when calling ImportsApi#runImport");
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
| **importRunRequest** | [**ImportRunRequest**](ImportRunRequest.md)|  | |

### Return type

null (empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: Not defined

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Import report or dry-run preview |  -  |

