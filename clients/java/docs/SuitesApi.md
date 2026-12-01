# SuitesApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createSuite**](SuitesApi.md#createSuite) | **POST** /api/v1/projects/{project_id}/suites | Create suite |
| [**deleteSuite**](SuitesApi.md#deleteSuite) | **DELETE** /api/v1/projects/{project_id}/suites/{suite_id} | Delete suite |
| [**getSuite**](SuitesApi.md#getSuite) | **GET** /api/v1/projects/{project_id}/suites/{suite_id} | Get suite |
| [**listSuitesProjectsSuites**](SuitesApi.md#listSuitesProjectsSuites) | **GET** /api/v1/projects/{project_id}/suites | List suites |
| [**updateSuite**](SuitesApi.md#updateSuite) | **PUT** /api/v1/projects/{project_id}/suites/{suite_id} | Update suite |


<a id="createSuite"></a>
# **createSuite**
> Suite createSuite(projectId, createSuite)

Create suite

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.SuitesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    SuitesApi apiInstance = new SuitesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    CreateSuite createSuite = new CreateSuite(); // CreateSuite | 
    try {
      Suite result = apiInstance.createSuite(projectId, createSuite);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling SuitesApi#createSuite");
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
| **createSuite** | [**CreateSuite**](CreateSuite.md)|  | |

### Return type

[**Suite**](Suite.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created suite/folder |  -  |

<a id="deleteSuite"></a>
# **deleteSuite**
> deleteSuite(projectId, suiteId, onNonempty)

Delete suite

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.SuitesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    SuitesApi apiInstance = new SuitesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID suiteId = UUID.randomUUID(); // UUID | Suite/folder id
    String onNonempty = "onNonempty_example"; // String | move_to_parent (default) or delete_cases
    try {
      apiInstance.deleteSuite(projectId, suiteId, onNonempty);
    } catch (ApiException e) {
      System.err.println("Exception when calling SuitesApi#deleteSuite");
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
| **suiteId** | **UUID**| Suite/folder id | |
| **onNonempty** | **String**| move_to_parent (default) or delete_cases | [optional] |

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

<a id="getSuite"></a>
# **getSuite**
> Suite getSuite(projectId, suiteId)

Get suite

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.SuitesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    SuitesApi apiInstance = new SuitesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID suiteId = UUID.randomUUID(); // UUID | Suite/folder id
    try {
      Suite result = apiInstance.getSuite(projectId, suiteId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling SuitesApi#getSuite");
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
| **suiteId** | **UUID**| Suite/folder id | |

### Return type

[**Suite**](Suite.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Suite |  -  |

<a id="listSuitesProjectsSuites"></a>
# **listSuitesProjectsSuites**
> List&lt;Suite&gt; listSuitesProjectsSuites(projectId)

List suites

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.SuitesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    SuitesApi apiInstance = new SuitesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      List<Suite> result = apiInstance.listSuitesProjectsSuites(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling SuitesApi#listSuitesProjectsSuites");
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

[**List&lt;Suite&gt;**](Suite.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | List suites/folders with recursive case_count |  -  |

<a id="updateSuite"></a>
# **updateSuite**
> Suite updateSuite(projectId, suiteId, updateSuite)

Update suite

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.SuitesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    SuitesApi apiInstance = new SuitesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID suiteId = UUID.randomUUID(); // UUID | Suite/folder id
    UpdateSuite updateSuite = new UpdateSuite(); // UpdateSuite | 
    try {
      Suite result = apiInstance.updateSuite(projectId, suiteId, updateSuite);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling SuitesApi#updateSuite");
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
| **suiteId** | **UUID**| Suite/folder id | |
| **updateSuite** | [**UpdateSuite**](UpdateSuite.md)|  | |

### Return type

[**Suite**](Suite.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated suite/folder |  -  |

