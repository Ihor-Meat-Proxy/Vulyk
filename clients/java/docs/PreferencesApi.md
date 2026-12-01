# PreferencesApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**deleteCaseListColumns**](PreferencesApi.md#deleteCaseListColumns) | **DELETE** /api/v1/projects/{project_id}/preferences/case-list-columns | Delete case list columns |
| [**getCaseListColumns**](PreferencesApi.md#getCaseListColumns) | **GET** /api/v1/projects/{project_id}/preferences/case-list-columns | Get case list columns |
| [**putCaseListColumns**](PreferencesApi.md#putCaseListColumns) | **PUT** /api/v1/projects/{project_id}/preferences/case-list-columns | Put case list columns |


<a id="deleteCaseListColumns"></a>
# **deleteCaseListColumns**
> CaseListColumnsConfig deleteCaseListColumns(projectId)

Delete case list columns

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.PreferencesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    PreferencesApi apiInstance = new PreferencesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      CaseListColumnsConfig result = apiInstance.deleteCaseListColumns(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling PreferencesApi#deleteCaseListColumns");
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

[**CaseListColumnsConfig**](CaseListColumnsConfig.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Reset to default |  -  |

<a id="getCaseListColumns"></a>
# **getCaseListColumns**
> CaseListColumnsConfig getCaseListColumns(projectId)

Get case list columns

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.PreferencesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    PreferencesApi apiInstance = new PreferencesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      CaseListColumnsConfig result = apiInstance.getCaseListColumns(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling PreferencesApi#getCaseListColumns");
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

[**CaseListColumnsConfig**](CaseListColumnsConfig.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Case list column preferences (defaults when unset) |  -  |

<a id="putCaseListColumns"></a>
# **putCaseListColumns**
> CaseListColumnsConfig putCaseListColumns(projectId, caseListColumnsConfig)

Put case list columns

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.PreferencesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    PreferencesApi apiInstance = new PreferencesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    CaseListColumnsConfig caseListColumnsConfig = new CaseListColumnsConfig(); // CaseListColumnsConfig | 
    try {
      CaseListColumnsConfig result = apiInstance.putCaseListColumns(projectId, caseListColumnsConfig);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling PreferencesApi#putCaseListColumns");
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
| **caseListColumnsConfig** | [**CaseListColumnsConfig**](CaseListColumnsConfig.md)|  | |

### Return type

[**CaseListColumnsConfig**](CaseListColumnsConfig.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Saved preferences |  -  |

