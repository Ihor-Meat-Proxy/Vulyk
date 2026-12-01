# PlansApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createPlan**](PlansApi.md#createPlan) | **POST** /api/v1/projects/{project_id}/plans | Create plan |
| [**deletePlan**](PlansApi.md#deletePlan) | **DELETE** /api/v1/projects/{project_id}/plans/{plan_id} | Delete plan |
| [**getPlan**](PlansApi.md#getPlan) | **GET** /api/v1/projects/{project_id}/plans/{plan_id} | Get plan |
| [**listPlans**](PlansApi.md#listPlans) | **GET** /api/v1/projects/{project_id}/plans | List plans |
| [**updatePlan**](PlansApi.md#updatePlan) | **PUT** /api/v1/projects/{project_id}/plans/{plan_id} | Update plan |


<a id="createPlan"></a>
# **createPlan**
> TestPlanDetail createPlan(projectId, createPlan)

Create plan

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.PlansApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    PlansApi apiInstance = new PlansApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    CreatePlan createPlan = new CreatePlan(); // CreatePlan | 
    try {
      TestPlanDetail result = apiInstance.createPlan(projectId, createPlan);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling PlansApi#createPlan");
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
| **createPlan** | [**CreatePlan**](CreatePlan.md)|  | |

### Return type

[**TestPlanDetail**](TestPlanDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created |  -  |

<a id="deletePlan"></a>
# **deletePlan**
> deletePlan(projectId, planId)

Delete plan

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.PlansApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    PlansApi apiInstance = new PlansApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID planId = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.deletePlan(projectId, planId);
    } catch (ApiException e) {
      System.err.println("Exception when calling PlansApi#deletePlan");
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
| **planId** | **UUID**|  | |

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

<a id="getPlan"></a>
# **getPlan**
> TestPlanDetail getPlan(projectId, planId)

Get plan

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.PlansApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    PlansApi apiInstance = new PlansApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID planId = UUID.randomUUID(); // UUID | 
    try {
      TestPlanDetail result = apiInstance.getPlan(projectId, planId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling PlansApi#getPlan");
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
| **planId** | **UUID**|  | |

### Return type

[**TestPlanDetail**](TestPlanDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Plan |  -  |

<a id="listPlans"></a>
# **listPlans**
> List&lt;TestPlan&gt; listPlans(projectId)

List plans

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.PlansApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    PlansApi apiInstance = new PlansApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    try {
      List<TestPlan> result = apiInstance.listPlans(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling PlansApi#listPlans");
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

[**List&lt;TestPlan&gt;**](TestPlan.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Plans |  -  |

<a id="updatePlan"></a>
# **updatePlan**
> TestPlanDetail updatePlan(projectId, planId, updatePlan)

Update plan

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.PlansApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    PlansApi apiInstance = new PlansApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID planId = UUID.randomUUID(); // UUID | 
    UpdatePlan updatePlan = new UpdatePlan(); // UpdatePlan | 
    try {
      TestPlanDetail result = apiInstance.updatePlan(projectId, planId, updatePlan);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling PlansApi#updatePlan");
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
| **planId** | **UUID**|  | |
| **updatePlan** | [**UpdatePlan**](UpdatePlan.md)|  | |

### Return type

[**TestPlanDetail**](TestPlanDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated |  -  |

