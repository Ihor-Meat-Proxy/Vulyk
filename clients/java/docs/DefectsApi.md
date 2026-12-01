# DefectsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createDefect**](DefectsApi.md#createDefect) | **POST** /api/v1/projects/{project_id}/defects | Create defect |
| [**getDefect**](DefectsApi.md#getDefect) | **GET** /api/v1/projects/{project_id}/defects/{defect_id} | Get defect |
| [**linkDefect**](DefectsApi.md#linkDefect) | **POST** /api/v1/projects/{project_id}/defects:link | Link defect |
| [**listDefects**](DefectsApi.md#listDefects) | **GET** /api/v1/projects/{project_id}/defects | List defects |
| [**updateDefect**](DefectsApi.md#updateDefect) | **PUT** /api/v1/projects/{project_id}/defects/{defect_id} | Update defect |


<a id="createDefect"></a>
# **createDefect**
> DefectView createDefect(projectId, createDefectRequest)

Create defect

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DefectsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DefectsApi apiInstance = new DefectsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    CreateDefectRequest createDefectRequest = new CreateDefectRequest(); // CreateDefectRequest | 
    try {
      DefectView result = apiInstance.createDefect(projectId, createDefectRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling DefectsApi#createDefect");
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
| **createDefectRequest** | [**CreateDefectRequest**](CreateDefectRequest.md)|  | |

### Return type

[**DefectView**](DefectView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created |  -  |

<a id="getDefect"></a>
# **getDefect**
> DefectView getDefect(projectId, defectId)

Get defect

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DefectsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DefectsApi apiInstance = new DefectsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID defectId = UUID.randomUUID(); // UUID | 
    try {
      DefectView result = apiInstance.getDefect(projectId, defectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling DefectsApi#getDefect");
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
| **defectId** | **UUID**|  | |

### Return type

[**DefectView**](DefectView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Defect |  -  |

<a id="linkDefect"></a>
# **linkDefect**
> DefectView linkDefect(projectId, linkDefectRequest)

Link defect

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DefectsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DefectsApi apiInstance = new DefectsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    LinkDefectRequest linkDefectRequest = new LinkDefectRequest(); // LinkDefectRequest | 
    try {
      DefectView result = apiInstance.linkDefect(projectId, linkDefectRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling DefectsApi#linkDefect");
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
| **linkDefectRequest** | [**LinkDefectRequest**](LinkDefectRequest.md)|  | |

### Return type

[**DefectView**](DefectView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Linked |  -  |

<a id="listDefects"></a>
# **listDefects**
> List&lt;DefectView&gt; listDefects(projectId, status, caseId, resultId, integrationId, q, limit, offset)

List defects

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DefectsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DefectsApi apiInstance = new DefectsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String status = "status_example"; // String | 
    UUID caseId = UUID.randomUUID(); // UUID | 
    UUID resultId = UUID.randomUUID(); // UUID | 
    UUID integrationId = UUID.randomUUID(); // UUID | 
    String q = "q_example"; // String | 
    Long limit = 56L; // Long | 
    Long offset = 56L; // Long | 
    try {
      List<DefectView> result = apiInstance.listDefects(projectId, status, caseId, resultId, integrationId, q, limit, offset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling DefectsApi#listDefects");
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
| **status** | **String**|  | [optional] |
| **caseId** | **UUID**|  | [optional] |
| **resultId** | **UUID**|  | [optional] |
| **integrationId** | **UUID**|  | [optional] |
| **q** | **String**|  | [optional] |
| **limit** | **Long**|  | [optional] |
| **offset** | **Long**|  | [optional] |

### Return type

[**List&lt;DefectView&gt;**](DefectView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Defects |  -  |

<a id="updateDefect"></a>
# **updateDefect**
> DefectView updateDefect(projectId, defectId, updateDefectRequest)

Update defect

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DefectsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DefectsApi apiInstance = new DefectsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID defectId = UUID.randomUUID(); // UUID | 
    UpdateDefectRequest updateDefectRequest = new UpdateDefectRequest(); // UpdateDefectRequest | 
    try {
      DefectView result = apiInstance.updateDefect(projectId, defectId, updateDefectRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling DefectsApi#updateDefect");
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
| **defectId** | **UUID**|  | |
| **updateDefectRequest** | [**UpdateDefectRequest**](UpdateDefectRequest.md)|  | |

### Return type

[**DefectView**](DefectView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated |  -  |

