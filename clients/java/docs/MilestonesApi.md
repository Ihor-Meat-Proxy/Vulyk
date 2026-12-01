# MilestonesApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createMilestone**](MilestonesApi.md#createMilestone) | **POST** /api/v1/projects/{project_id}/milestones | Create milestone |
| [**deleteMilestone**](MilestonesApi.md#deleteMilestone) | **DELETE** /api/v1/projects/{project_id}/milestones/{milestone_id} | Delete milestone |
| [**getMilestone**](MilestonesApi.md#getMilestone) | **GET** /api/v1/projects/{project_id}/milestones/{milestone_id} | Get milestone |
| [**getMilestoneReport**](MilestonesApi.md#getMilestoneReport) | **GET** /api/v1/projects/{project_id}/milestones/{milestone_id}/report | Get milestone report |
| [**listMilestones**](MilestonesApi.md#listMilestones) | **GET** /api/v1/projects/{project_id}/milestones | List milestones |
| [**updateMilestone**](MilestonesApi.md#updateMilestone) | **PUT** /api/v1/projects/{project_id}/milestones/{milestone_id} | Update milestone |


<a id="createMilestone"></a>
# **createMilestone**
> Milestone createMilestone(projectId, createMilestone)

Create milestone

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.MilestonesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    MilestonesApi apiInstance = new MilestonesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    CreateMilestone createMilestone = new CreateMilestone(); // CreateMilestone | 
    try {
      Milestone result = apiInstance.createMilestone(projectId, createMilestone);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling MilestonesApi#createMilestone");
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
| **createMilestone** | [**CreateMilestone**](CreateMilestone.md)|  | |

### Return type

[**Milestone**](Milestone.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created |  -  |

<a id="deleteMilestone"></a>
# **deleteMilestone**
> deleteMilestone(projectId, milestoneId)

Delete milestone

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.MilestonesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    MilestonesApi apiInstance = new MilestonesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID milestoneId = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.deleteMilestone(projectId, milestoneId);
    } catch (ApiException e) {
      System.err.println("Exception when calling MilestonesApi#deleteMilestone");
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
| **milestoneId** | **UUID**|  | |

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

<a id="getMilestone"></a>
# **getMilestone**
> Milestone getMilestone(projectId, milestoneId)

Get milestone

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.MilestonesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    MilestonesApi apiInstance = new MilestonesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID milestoneId = UUID.randomUUID(); // UUID | 
    try {
      Milestone result = apiInstance.getMilestone(projectId, milestoneId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling MilestonesApi#getMilestone");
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
| **milestoneId** | **UUID**|  | |

### Return type

[**Milestone**](Milestone.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Milestone |  -  |

<a id="getMilestoneReport"></a>
# **getMilestoneReport**
> MilestoneReport getMilestoneReport(projectId, milestoneId)

Get milestone report

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.MilestonesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    MilestonesApi apiInstance = new MilestonesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID milestoneId = UUID.randomUUID(); // UUID | 
    try {
      MilestoneReport result = apiInstance.getMilestoneReport(projectId, milestoneId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling MilestonesApi#getMilestoneReport");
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
| **milestoneId** | **UUID**|  | |

### Return type

[**MilestoneReport**](MilestoneReport.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Milestone report |  -  |

<a id="listMilestones"></a>
# **listMilestones**
> List&lt;Milestone&gt; listMilestones(projectId)

List milestones

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.MilestonesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    MilestonesApi apiInstance = new MilestonesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    try {
      List<Milestone> result = apiInstance.listMilestones(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling MilestonesApi#listMilestones");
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

[**List&lt;Milestone&gt;**](Milestone.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Milestones |  -  |

<a id="updateMilestone"></a>
# **updateMilestone**
> Milestone updateMilestone(projectId, milestoneId, updateMilestone)

Update milestone

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.MilestonesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    MilestonesApi apiInstance = new MilestonesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID milestoneId = UUID.randomUUID(); // UUID | 
    UpdateMilestone updateMilestone = new UpdateMilestone(); // UpdateMilestone | 
    try {
      Milestone result = apiInstance.updateMilestone(projectId, milestoneId, updateMilestone);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling MilestonesApi#updateMilestone");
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
| **milestoneId** | **UUID**|  | |
| **updateMilestone** | [**UpdateMilestone**](UpdateMilestone.md)|  | |

### Return type

[**Milestone**](Milestone.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated |  -  |

