# RunsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**abandonRun**](RunsApi.md#abandonRun) | **POST** /api/v1/projects/{project_id}/runs/{run_id}/abandon | Abandon run |
| [**createResult**](RunsApi.md#createResult) | **POST** /api/v1/projects/{project_id}/runs/{run_id}/results/execute | Create result |
| [**createRun**](RunsApi.md#createRun) | **POST** /api/v1/projects/{project_id}/runs | Create run |
| [**deleteRun**](RunsApi.md#deleteRun) | **DELETE** /api/v1/projects/{project_id}/runs/{run_id} | Delete run |
| [**deleteRunById**](RunsApi.md#deleteRunById) | **DELETE** /api/v1/runs/{id} | Delete run by id |
| [**getRunById**](RunsApi.md#getRunById) | **GET** /api/v1/runs/{id} | Get run by id |
| [**getRunItem**](RunsApi.md#getRunItem) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id} | Get run item |
| [**getRunProjectsRuns**](RunsApi.md#getRunProjectsRuns) | **GET** /api/v1/projects/{project_id}/runs/{run_id} | Get run |
| [**ingestResults**](RunsApi.md#ingestResults) | **POST** /api/v1/projects/{project_id}/runs/{run_id}/results | Ingest results |
| [**listResults**](RunsApi.md#listResults) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/results | List results |
| [**listResultsById**](RunsApi.md#listResultsById) | **GET** /api/v1/runs/{id}/results | List results by id |
| [**listRunItemResults**](RunsApi.md#listRunItemResults) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}/results | List run item results |
| [**listRunItems**](RunsApi.md#listRunItems) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/items | List run items |
| [**listRunResultsHistoryEndpoint**](RunsApi.md#listRunResultsHistoryEndpoint) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/results/history | List run results history endpoint |
| [**listRunsProjectsRuns**](RunsApi.md#listRunsProjectsRuns) | **GET** /api/v1/projects/{project_id}/runs | List runs |
| [**triggerRun**](RunsApi.md#triggerRun) | **POST** /api/v1/projects/{project_id}/runs/{run_id}/trigger | Trigger run |
| [**updateRun**](RunsApi.md#updateRun) | **PUT** /api/v1/projects/{project_id}/runs/{run_id} | Update run |
| [**updateRunById**](RunsApi.md#updateRunById) | **PUT** /api/v1/runs/{id} | Update run by id |
| [**updateRunItem**](RunsApi.md#updateRunItem) | **PUT** /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id} | Update run item |


<a id="abandonRun"></a>
# **abandonRun**
> TestRun abandonRun(projectId, runId, abandonRunRequest)

Abandon run

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    AbandonRunRequest abandonRunRequest = new AbandonRunRequest(); // AbandonRunRequest | 
    try {
      TestRun result = apiInstance.abandonRun(projectId, runId, abandonRunRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#abandonRun");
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
| **abandonRunRequest** | [**AbandonRunRequest**](AbandonRunRequest.md)|  | |

### Return type

[**TestRun**](TestRun.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Run marked cancelled |  -  |
| **400** | Bad request (RFC 9457 problem+json) |  -  |
| **403** | Forbidden (RFC 9457 problem+json) |  -  |

<a id="createResult"></a>
# **createResult**
> TestResultDetail createResult(projectId, runId, createResult)

Create result

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    CreateResult createResult = new CreateResult(); // CreateResult | 
    try {
      TestResultDetail result = apiInstance.createResult(projectId, runId, createResult);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#createResult");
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
| **createResult** | [**CreateResult**](CreateResult.md)|  | |

### Return type

[**TestResultDetail**](TestResultDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Manual execution result |  -  |

<a id="createRun"></a>
# **createRun**
> TestRunDetail createRun(projectId, createRun)

Create run

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    CreateRun createRun = new CreateRun(); // CreateRun | 
    try {
      TestRunDetail result = apiInstance.createRun(projectId, createRun);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#createRun");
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
| **createRun** | [**CreateRun**](CreateRun.md)|  | |

### Return type

[**TestRunDetail**](TestRunDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created run |  -  |

<a id="deleteRun"></a>
# **deleteRun**
> deleteRun(projectId, runId)

Delete run

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    try {
      apiInstance.deleteRun(projectId, runId);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#deleteRun");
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

<a id="deleteRunById"></a>
# **deleteRunById**
> deleteRunById(id)

Delete run by id

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    String id = "id_example"; // String | Run UUID, display_id, or slug
    try {
      apiInstance.deleteRunById(id);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#deleteRunById");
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
| **id** | **String**| Run UUID, display_id, or slug | |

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

<a id="getRunById"></a>
# **getRunById**
> TestRun getRunById(id)

Get run by id

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    String id = "id_example"; // String | Run UUID, display_id, or slug
    try {
      TestRun result = apiInstance.getRunById(id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#getRunById");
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
| **id** | **String**| Run UUID, display_id, or slug | |

### Return type

[**TestRun**](TestRun.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="getRunItem"></a>
# **getRunItem**
> RunItemExecution getRunItem(projectId, runId, itemId)

Get run item

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    UUID itemId = UUID.randomUUID(); // UUID | 
    try {
      RunItemExecution result = apiInstance.getRunItem(projectId, runId, itemId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#getRunItem");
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
| **itemId** | **UUID**|  | |

### Return type

[**RunItemExecution**](RunItemExecution.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Execution view |  -  |

<a id="getRunProjectsRuns"></a>
# **getRunProjectsRuns**
> TestRunDetail getRunProjectsRuns(projectId, runId)

Get run

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    try {
      TestRunDetail result = apiInstance.getRunProjectsRuns(projectId, runId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#getRunProjectsRuns");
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

[**TestRunDetail**](TestRunDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Run detail |  -  |

<a id="ingestResults"></a>
# **ingestResults**
> List&lt;TestResult&gt; ingestResults(projectId, runId, bulkIngestResults)

Ingest results

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    BulkIngestResults bulkIngestResults = new BulkIngestResults(); // BulkIngestResults | 
    try {
      List<TestResult> result = apiInstance.ingestResults(projectId, runId, bulkIngestResults);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#ingestResults");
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
| **bulkIngestResults** | [**BulkIngestResults**](BulkIngestResults.md)|  | |

### Return type

[**List&lt;TestResult&gt;**](TestResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Ingested results |  -  |

<a id="listResults"></a>
# **listResults**
> PageTestResult listResults(projectId, runId, limit, offset, configurationId)

List results

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    Long limit = 56L; // Long | Page size (default 50, max 500)
    Long offset = 56L; // Long | 
    UUID configurationId = UUID.randomUUID(); // UUID | Filter by run matrix cell
    try {
      PageTestResult result = apiInstance.listResults(projectId, runId, limit, offset, configurationId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#listResults");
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
| **limit** | **Long**| Page size (default 50, max 500) | [optional] |
| **offset** | **Long**|  | [optional] |
| **configurationId** | **UUID**| Filter by run matrix cell | [optional] |

### Return type

[**PageTestResult**](PageTestResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Results |  -  |

<a id="listResultsById"></a>
# **listResultsById**
> PageTestResult listResultsById(id, limit, offset)

List results by id

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    String id = "id_example"; // String | Run UUID, display_id, or slug
    Long limit = 56L; // Long | Page size (default 50, max 500)
    Long offset = 56L; // Long | 
    try {
      PageTestResult result = apiInstance.listResultsById(id, limit, offset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#listResultsById");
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
| **id** | **String**| Run UUID, display_id, or slug | |
| **limit** | **Long**| Page size (default 50, max 500) | [optional] |
| **offset** | **Long**|  | [optional] |

### Return type

[**PageTestResult**](PageTestResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listRunItemResults"></a>
# **listRunItemResults**
> List&lt;TestResultHistoryItem&gt; listRunItemResults(projectId, runId, itemId)

List run item results

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    UUID itemId = UUID.randomUUID(); // UUID | 
    try {
      List<TestResultHistoryItem> result = apiInstance.listRunItemResults(projectId, runId, itemId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#listRunItemResults");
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
| **itemId** | **UUID**|  | |

### Return type

[**List&lt;TestResultHistoryItem&gt;**](TestResultHistoryItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Per-case result history timeline |  -  |

<a id="listRunItems"></a>
# **listRunItems**
> PageRunItemView listRunItems(projectId, runId, limit, offset)

List run items

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    Long limit = 56L; // Long | Page size (default 50, max 500)
    Long offset = 56L; // Long | 
    try {
      PageRunItemView result = apiInstance.listRunItems(projectId, runId, limit, offset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#listRunItems");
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
| **limit** | **Long**| Page size (default 50, max 500) | [optional] |
| **offset** | **Long**|  | [optional] |

### Return type

[**PageRunItemView**](PageRunItemView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Run items |  -  |

<a id="listRunResultsHistoryEndpoint"></a>
# **listRunResultsHistoryEndpoint**
> List&lt;TestResultHistoryItem&gt; listRunResultsHistoryEndpoint(projectId, runId, caseId)

List run results history endpoint

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    UUID caseId = UUID.randomUUID(); // UUID | 
    try {
      List<TestResultHistoryItem> result = apiInstance.listRunResultsHistoryEndpoint(projectId, runId, caseId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#listRunResultsHistoryEndpoint");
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
| **caseId** | **UUID**|  | [optional] |

### Return type

[**List&lt;TestResultHistoryItem&gt;**](TestResultHistoryItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Run-level result history |  -  |

<a id="listRunsProjectsRuns"></a>
# **listRunsProjectsRuns**
> PageTestRun listRunsProjectsRuns(projectId, status, limit, offset)

List runs

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String status = "status_example"; // String | 
    Long limit = 56L; // Long | 
    Long offset = 56L; // Long | 
    try {
      PageTestRun result = apiInstance.listRunsProjectsRuns(projectId, status, limit, offset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#listRunsProjectsRuns");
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
| **limit** | **Long**|  | [optional] |
| **offset** | **Long**|  | [optional] |

### Return type

[**PageTestRun**](PageTestRun.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Runs |  -  |

<a id="triggerRun"></a>
# **triggerRun**
> TestRun triggerRun(projectId, runId)

Trigger run

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    try {
      TestRun result = apiInstance.triggerRun(projectId, runId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#triggerRun");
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

[**TestRun**](TestRun.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Triggered |  -  |

<a id="updateRun"></a>
# **updateRun**
> TestRunDetail updateRun(projectId, runId, updateRun)

Update run

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    UpdateRun updateRun = new UpdateRun(); // UpdateRun | 
    try {
      TestRunDetail result = apiInstance.updateRun(projectId, runId, updateRun);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#updateRun");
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
| **updateRun** | [**UpdateRun**](UpdateRun.md)|  | |

### Return type

[**TestRunDetail**](TestRunDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated |  -  |

<a id="updateRunById"></a>
# **updateRunById**
> TestRun updateRunById(id, updateRun)

Update run by id

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    String id = "id_example"; // String | Run UUID, display_id, or slug
    UpdateRun updateRun = new UpdateRun(); // UpdateRun | 
    try {
      TestRun result = apiInstance.updateRunById(id, updateRun);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#updateRunById");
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
| **id** | **String**| Run UUID, display_id, or slug | |
| **updateRun** | [**UpdateRun**](UpdateRun.md)|  | |

### Return type

[**TestRun**](TestRun.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="updateRunItem"></a>
# **updateRunItem**
> RunItemView updateRunItem(projectId, runId, itemId, updateRunItem)

Update run item

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RunsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RunsApi apiInstance = new RunsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    UUID itemId = UUID.randomUUID(); // UUID | 
    UpdateRunItem updateRunItem = new UpdateRunItem(); // UpdateRunItem | 
    try {
      RunItemView result = apiInstance.updateRunItem(projectId, runId, itemId, updateRunItem);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RunsApi#updateRunItem");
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
| **itemId** | **UUID**|  | |
| **updateRunItem** | [**UpdateRunItem**](UpdateRunItem.md)|  | |

### Return type

[**RunItemView**](RunItemView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated item |  -  |

