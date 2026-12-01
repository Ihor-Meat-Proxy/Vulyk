# SharedStepsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createSharedStep**](SharedStepsApi.md#createSharedStep) | **POST** /api/v1/projects/{project_id}/shared-steps | Create shared step |
| [**deleteSharedStep**](SharedStepsApi.md#deleteSharedStep) | **DELETE** /api/v1/projects/{project_id}/shared-steps/{shared_step_id} | Delete shared step |
| [**getSharedStep**](SharedStepsApi.md#getSharedStep) | **GET** /api/v1/projects/{project_id}/shared-steps/{shared_step_id} | Get shared step |
| [**listSharedSteps**](SharedStepsApi.md#listSharedSteps) | **GET** /api/v1/projects/{project_id}/shared-steps | List shared steps |
| [**updateSharedStep**](SharedStepsApi.md#updateSharedStep) | **PUT** /api/v1/projects/{project_id}/shared-steps/{shared_step_id} | Update shared step |


<a id="createSharedStep"></a>
# **createSharedStep**
> SharedStepDetail createSharedStep(projectId, createSharedStep)

Create shared step

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.SharedStepsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    SharedStepsApi apiInstance = new SharedStepsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    CreateSharedStep createSharedStep = new CreateSharedStep(); // CreateSharedStep | 
    try {
      SharedStepDetail result = apiInstance.createSharedStep(projectId, createSharedStep);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling SharedStepsApi#createSharedStep");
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
| **createSharedStep** | [**CreateSharedStep**](CreateSharedStep.md)|  | |

### Return type

[**SharedStepDetail**](SharedStepDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created |  -  |
| **409** | Conflict (RFC 9457 problem+json) |  -  |

<a id="deleteSharedStep"></a>
# **deleteSharedStep**
> deleteSharedStep(projectId, sharedStepId)

Delete shared step

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.SharedStepsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    SharedStepsApi apiInstance = new SharedStepsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID sharedStepId = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.deleteSharedStep(projectId, sharedStepId);
    } catch (ApiException e) {
      System.err.println("Exception when calling SharedStepsApi#deleteSharedStep");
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
| **sharedStepId** | **UUID**|  | |

### Return type

null (empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **204** | Deleted |  -  |
| **409** | Conflict (RFC 9457 problem+json) |  -  |

<a id="getSharedStep"></a>
# **getSharedStep**
> SharedStepDetail getSharedStep(projectId, sharedStepId)

Get shared step

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.SharedStepsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    SharedStepsApi apiInstance = new SharedStepsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID sharedStepId = UUID.randomUUID(); // UUID | 
    try {
      SharedStepDetail result = apiInstance.getSharedStep(projectId, sharedStepId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling SharedStepsApi#getSharedStep");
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
| **sharedStepId** | **UUID**|  | |

### Return type

[**SharedStepDetail**](SharedStepDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Shared step with lines |  -  |

<a id="listSharedSteps"></a>
# **listSharedSteps**
> List&lt;SharedStepSummary&gt; listSharedSteps(projectId)

List shared steps

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.SharedStepsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    SharedStepsApi apiInstance = new SharedStepsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    try {
      List<SharedStepSummary> result = apiInstance.listSharedSteps(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling SharedStepsApi#listSharedSteps");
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

[**List&lt;SharedStepSummary&gt;**](SharedStepSummary.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Shared steps with usage counts |  -  |

<a id="updateSharedStep"></a>
# **updateSharedStep**
> SharedStepDetail updateSharedStep(projectId, sharedStepId, updateSharedStep)

Update shared step

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.SharedStepsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    SharedStepsApi apiInstance = new SharedStepsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID sharedStepId = UUID.randomUUID(); // UUID | 
    UpdateSharedStep updateSharedStep = new UpdateSharedStep(); // UpdateSharedStep | 
    try {
      SharedStepDetail result = apiInstance.updateSharedStep(projectId, sharedStepId, updateSharedStep);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling SharedStepsApi#updateSharedStep");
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
| **sharedStepId** | **UUID**|  | |
| **updateSharedStep** | [**UpdateSharedStep**](UpdateSharedStep.md)|  | |

### Return type

[**SharedStepDetail**](SharedStepDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated |  -  |
| **409** | Conflict (RFC 9457 problem+json) |  -  |

