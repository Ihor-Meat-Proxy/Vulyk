# ExecutionsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**caseExecutions**](ExecutionsApi.md#caseExecutions) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/executions | Case executions |
| [**createCampaign**](ExecutionsApi.md#createCampaign) | **POST** /api/v1/projects/{project_id}/campaigns | Create campaign |
| [**createIteration**](ExecutionsApi.md#createIteration) | **POST** /api/v1/projects/{project_id}/campaigns/{campaign_id}/iterations | Create iteration |
| [**createIterationTop**](ExecutionsApi.md#createIterationTop) | **POST** /api/v1/projects/{project_id}/iterations | Create iteration top |
| [**deleteCampaign**](ExecutionsApi.md#deleteCampaign) | **DELETE** /api/v1/projects/{project_id}/campaigns/{campaign_id} | Delete campaign |
| [**deleteIteration**](ExecutionsApi.md#deleteIteration) | **DELETE** /api/v1/projects/{project_id}/iterations/{iteration_id} | Delete iteration |
| [**deleteSuiteRun**](ExecutionsApi.md#deleteSuiteRun) | **DELETE** /api/v1/projects/{project_id}/suites-runs/{run_id} | Delete suite run |
| [**executionsTree**](ExecutionsApi.md#executionsTree) | **GET** /api/v1/projects/{project_id}/executions/tree | Executions tree |
| [**getCampaign**](ExecutionsApi.md#getCampaign) | **GET** /api/v1/projects/{project_id}/campaigns/{campaign_id} | Get campaign |
| [**getIteration**](ExecutionsApi.md#getIteration) | **GET** /api/v1/projects/{project_id}/iterations/{iteration_id} | Get iteration |
| [**iterationDashboard**](ExecutionsApi.md#iterationDashboard) | **GET** /api/v1/projects/{project_id}/iterations/{iteration_id}/dashboard | Iteration dashboard |
| [**listCampaignIterations**](ExecutionsApi.md#listCampaignIterations) | **GET** /api/v1/projects/{project_id}/campaigns/{campaign_id}/iterations | List campaign iterations |
| [**listCampaigns**](ExecutionsApi.md#listCampaigns) | **GET** /api/v1/projects/{project_id}/campaigns | List campaigns |
| [**listIterationItems**](ExecutionsApi.md#listIterationItems) | **GET** /api/v1/projects/{project_id}/iterations/{iteration_id}/items | List iteration items |
| [**listIterations**](ExecutionsApi.md#listIterations) | **GET** /api/v1/projects/{project_id}/iterations | List iterations |
| [**listSuiteResults**](ExecutionsApi.md#listSuiteResults) | **GET** /api/v1/projects/{project_id}/suites-runs/{run_id}/results | List suite results |
| [**listSuitesProjectsIterationsSuites**](ExecutionsApi.md#listSuitesProjectsIterationsSuites) | **GET** /api/v1/projects/{project_id}/iterations/{iteration_id}/suites | List suites |
| [**rerunSuite**](ExecutionsApi.md#rerunSuite) | **POST** /api/v1/projects/{project_id}/suites-runs/{run_id} | Rerun suite |
| [**updateCampaign**](ExecutionsApi.md#updateCampaign) | **PUT** /api/v1/projects/{project_id}/campaigns/{campaign_id} | Update campaign |
| [**updateIteration**](ExecutionsApi.md#updateIteration) | **PUT** /api/v1/projects/{project_id}/iterations/{iteration_id} | Update iteration |


<a id="caseExecutions"></a>
# **caseExecutions**
> CaseExecutionHistoryPage caseExecutions(projectId, caseId, limit, offset)

Case executions

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID caseId = UUID.randomUUID(); // UUID | 
    Long limit = 56L; // Long | Page size (default 25, max 200)
    Long offset = 56L; // Long | Offset (default 0)
    try {
      CaseExecutionHistoryPage result = apiInstance.caseExecutions(projectId, caseId, limit, offset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#caseExecutions");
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
| **caseId** | **UUID**|  | |
| **limit** | **Long**| Page size (default 25, max 200) | [optional] |
| **offset** | **Long**| Offset (default 0) | [optional] |

### Return type

[**CaseExecutionHistoryPage**](CaseExecutionHistoryPage.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="createCampaign"></a>
# **createCampaign**
> Campaign createCampaign(projectId, createCampaign)

Create campaign

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    CreateCampaign createCampaign = new CreateCampaign(); // CreateCampaign | 
    try {
      Campaign result = apiInstance.createCampaign(projectId, createCampaign);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#createCampaign");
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
| **createCampaign** | [**CreateCampaign**](CreateCampaign.md)|  | |

### Return type

[**Campaign**](Campaign.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="createIteration"></a>
# **createIteration**
> Iteration createIteration(projectId, campaignId, createIteration)

Create iteration

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String campaignId = "campaignId_example"; // String | Campaign UUID or display_id
    CreateIteration createIteration = new CreateIteration(); // CreateIteration | 
    try {
      Iteration result = apiInstance.createIteration(projectId, campaignId, createIteration);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#createIteration");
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
| **campaignId** | **String**| Campaign UUID or display_id | |
| **createIteration** | [**CreateIteration**](CreateIteration.md)|  | |

### Return type

[**Iteration**](Iteration.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="createIterationTop"></a>
# **createIterationTop**
> Iteration createIterationTop(projectId, createIteration)

Create iteration top

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    CreateIteration createIteration = new CreateIteration(); // CreateIteration | 
    try {
      Iteration result = apiInstance.createIterationTop(projectId, createIteration);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#createIterationTop");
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
| **createIteration** | [**CreateIteration**](CreateIteration.md)|  | |

### Return type

[**Iteration**](Iteration.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="deleteCampaign"></a>
# **deleteCampaign**
> deleteCampaign(projectId, campaignId)

Delete campaign

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String campaignId = "campaignId_example"; // String | Campaign UUID or display_id
    try {
      apiInstance.deleteCampaign(projectId, campaignId);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#deleteCampaign");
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
| **campaignId** | **String**| Campaign UUID or display_id | |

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

<a id="deleteIteration"></a>
# **deleteIteration**
> deleteIteration(projectId, iterationId)

Delete iteration

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String iterationId = "iterationId_example"; // String | Iteration UUID or display_id
    try {
      apiInstance.deleteIteration(projectId, iterationId);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#deleteIteration");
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
| **iterationId** | **String**| Iteration UUID or display_id | |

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

<a id="deleteSuiteRun"></a>
# **deleteSuiteRun**
> deleteSuiteRun(projectId, runId)

Delete suite run

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    try {
      apiInstance.deleteSuiteRun(projectId, runId);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#deleteSuiteRun");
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
| **runId** | **String**| Run UUID, display_id, or slug | |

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

<a id="executionsTree"></a>
# **executionsTree**
> List&lt;ExecutionsTreeNode&gt; executionsTree(projectId)

Executions tree

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    try {
      List<ExecutionsTreeNode> result = apiInstance.executionsTree(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#executionsTree");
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

[**List&lt;ExecutionsTreeNode&gt;**](ExecutionsTreeNode.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Campaign/iteration tree |  -  |

<a id="getCampaign"></a>
# **getCampaign**
> Campaign getCampaign(projectId, campaignId)

Get campaign

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String campaignId = "campaignId_example"; // String | Campaign UUID or display_id
    try {
      Campaign result = apiInstance.getCampaign(projectId, campaignId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#getCampaign");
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
| **campaignId** | **String**| Campaign UUID or display_id | |

### Return type

[**Campaign**](Campaign.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="getIteration"></a>
# **getIteration**
> Iteration getIteration(projectId, iterationId)

Get iteration

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String iterationId = "iterationId_example"; // String | Iteration UUID or display_id
    try {
      Iteration result = apiInstance.getIteration(projectId, iterationId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#getIteration");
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
| **iterationId** | **String**| Iteration UUID or display_id | |

### Return type

[**Iteration**](Iteration.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="iterationDashboard"></a>
# **iterationDashboard**
> IterationDashboard iterationDashboard(projectId, iterationId)

Iteration dashboard

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String iterationId = "iterationId_example"; // String | Iteration UUID or display_id
    try {
      IterationDashboard result = apiInstance.iterationDashboard(projectId, iterationId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#iterationDashboard");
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
| **iterationId** | **String**| Iteration UUID or display_id | |

### Return type

[**IterationDashboard**](IterationDashboard.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listCampaignIterations"></a>
# **listCampaignIterations**
> List&lt;Iteration&gt; listCampaignIterations(projectId, campaignId)

List campaign iterations

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String campaignId = "campaignId_example"; // String | Campaign UUID or display_id
    try {
      List<Iteration> result = apiInstance.listCampaignIterations(projectId, campaignId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#listCampaignIterations");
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
| **campaignId** | **String**| Campaign UUID or display_id | |

### Return type

[**List&lt;Iteration&gt;**](Iteration.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listCampaigns"></a>
# **listCampaigns**
> List&lt;Campaign&gt; listCampaigns(projectId)

List campaigns

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    try {
      List<Campaign> result = apiInstance.listCampaigns(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#listCampaigns");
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

[**List&lt;Campaign&gt;**](Campaign.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listIterationItems"></a>
# **listIterationItems**
> List&lt;IterationItemView&gt; listIterationItems(projectId, iterationId)

List iteration items

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String iterationId = "iterationId_example"; // String | Iteration UUID or display_id
    try {
      List<IterationItemView> result = apiInstance.listIterationItems(projectId, iterationId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#listIterationItems");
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
| **iterationId** | **String**| Iteration UUID or display_id | |

### Return type

[**List&lt;IterationItemView&gt;**](IterationItemView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listIterations"></a>
# **listIterations**
> List&lt;Iteration&gt; listIterations(projectId)

List iterations

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    try {
      List<Iteration> result = apiInstance.listIterations(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#listIterations");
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

[**List&lt;Iteration&gt;**](Iteration.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listSuiteResults"></a>
# **listSuiteResults**
> PageSuiteResultRow listSuiteResults(projectId, runId, limit, offset)

List suite results

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    Long limit = 56L; // Long | Page size (default 25, max 200)
    Long offset = 56L; // Long | Offset (default 0)
    try {
      PageSuiteResultRow result = apiInstance.listSuiteResults(projectId, runId, limit, offset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#listSuiteResults");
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
| **runId** | **String**| Run UUID, display_id, or slug | |
| **limit** | **Long**| Page size (default 25, max 200) | [optional] |
| **offset** | **Long**| Offset (default 0) | [optional] |

### Return type

[**PageSuiteResultRow**](PageSuiteResultRow.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listSuitesProjectsIterationsSuites"></a>
# **listSuitesProjectsIterationsSuites**
> PageAutomatedSuite listSuitesProjectsIterationsSuites(projectId, iterationId, status, createdBy, q, limit, offset, sort)

List suites

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String iterationId = "iterationId_example"; // String | Iteration UUID or display_id
    String status = "status_example"; // String | Filter by suite status
    String createdBy = "createdBy_example"; // String | Filter by creator
    String q = "q_example"; // String | Search text
    Long limit = 56L; // Long | Page size (default 25, max 200)
    Long offset = 56L; // Long | Offset (default 0)
    String sort = "sort_example"; // String | Sort key (default created_at_desc)
    try {
      PageAutomatedSuite result = apiInstance.listSuitesProjectsIterationsSuites(projectId, iterationId, status, createdBy, q, limit, offset, sort);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#listSuitesProjectsIterationsSuites");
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
| **iterationId** | **String**| Iteration UUID or display_id | |
| **status** | **String**| Filter by suite status | [optional] |
| **createdBy** | **String**| Filter by creator | [optional] |
| **q** | **String**| Search text | [optional] |
| **limit** | **Long**| Page size (default 25, max 200) | [optional] |
| **offset** | **Long**| Offset (default 0) | [optional] |
| **sort** | **String**| Sort key (default created_at_desc) | [optional] |

### Return type

[**PageAutomatedSuite**](PageAutomatedSuite.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="rerunSuite"></a>
# **rerunSuite**
> AutomatedSuite rerunSuite(projectId, runId)

Rerun suite

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    try {
      AutomatedSuite result = apiInstance.rerunSuite(projectId, runId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#rerunSuite");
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
| **runId** | **String**| Run UUID, display_id, or slug | |

### Return type

[**AutomatedSuite**](AutomatedSuite.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Rerun stub / new suite shell |  -  |

<a id="updateCampaign"></a>
# **updateCampaign**
> Campaign updateCampaign(projectId, campaignId, updateCampaign)

Update campaign

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String campaignId = "campaignId_example"; // String | Campaign UUID or display_id
    UpdateCampaign updateCampaign = new UpdateCampaign(); // UpdateCampaign | 
    try {
      Campaign result = apiInstance.updateCampaign(projectId, campaignId, updateCampaign);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#updateCampaign");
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
| **campaignId** | **String**| Campaign UUID or display_id | |
| **updateCampaign** | [**UpdateCampaign**](UpdateCampaign.md)|  | |

### Return type

[**Campaign**](Campaign.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="updateIteration"></a>
# **updateIteration**
> Iteration updateIteration(projectId, iterationId, updateIteration)

Update iteration

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ExecutionsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ExecutionsApi apiInstance = new ExecutionsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String iterationId = "iterationId_example"; // String | Iteration UUID or display_id
    UpdateIteration updateIteration = new UpdateIteration(); // UpdateIteration | 
    try {
      Iteration result = apiInstance.updateIteration(projectId, iterationId, updateIteration);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ExecutionsApi#updateIteration");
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
| **iterationId** | **String**| Iteration UUID or display_id | |
| **updateIteration** | [**UpdateIteration**](UpdateIteration.md)|  | |

### Return type

[**Iteration**](Iteration.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

