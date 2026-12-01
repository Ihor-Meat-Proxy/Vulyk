# ConfigApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**exportConfig**](ConfigApi.md#exportConfig) | **POST** /api/v1/admin/config/export | Export config |
| [**importConfig**](ConfigApi.md#importConfig) | **POST** /api/v1/admin/config/import | Import config |
| [**importPreviewAdminConfig**](ConfigApi.md#importPreviewAdminConfig) | **POST** /api/v1/admin/config/import/preview | Import preview |


<a id="exportConfig"></a>
# **exportConfig**
> ConfigBundle exportConfig(configExportRequest)

Export config

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ConfigApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ConfigApi apiInstance = new ConfigApi(defaultClient);
    ConfigExportRequest configExportRequest = new ConfigExportRequest(); // ConfigExportRequest | 
    try {
      ConfigBundle result = apiInstance.exportConfig(configExportRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ConfigApi#exportConfig");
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
| **configExportRequest** | [**ConfigExportRequest**](ConfigExportRequest.md)|  | |

### Return type

[**ConfigBundle**](ConfigBundle.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Config bundle JSON |  -  |

<a id="importConfig"></a>
# **importConfig**
> ConfigImportPreview importConfig(configImportRequest)

Import config

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ConfigApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ConfigApi apiInstance = new ConfigApi(defaultClient);
    ConfigImportRequest configImportRequest = new ConfigImportRequest(); // ConfigImportRequest | 
    try {
      ConfigImportPreview result = apiInstance.importConfig(configImportRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ConfigApi#importConfig");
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
| **configImportRequest** | [**ConfigImportRequest**](ConfigImportRequest.md)|  | |

### Return type

[**ConfigImportPreview**](ConfigImportPreview.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="importPreviewAdminConfig"></a>
# **importPreviewAdminConfig**
> ConfigImportPreview importPreviewAdminConfig(configImportRequest)

Import preview

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ConfigApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ConfigApi apiInstance = new ConfigApi(defaultClient);
    ConfigImportRequest configImportRequest = new ConfigImportRequest(); // ConfigImportRequest | 
    try {
      ConfigImportPreview result = apiInstance.importPreviewAdminConfig(configImportRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ConfigApi#importPreviewAdminConfig");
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
| **configImportRequest** | [**ConfigImportRequest**](ConfigImportRequest.md)|  | |

### Return type

[**ConfigImportPreview**](ConfigImportPreview.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

