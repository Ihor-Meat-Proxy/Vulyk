# CiReportApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**closeCiRun**](CiReportApi.md#closeCiRun) | **POST** /api/v1/projects/{project_id}/ci/runs/{run_id}/close | Close ci run |
| [**createCiToken**](CiReportApi.md#createCiToken) | **POST** /api/v1/projects/{project_id}/ci-tokens | Create ci token |
| [**getCiRun**](CiReportApi.md#getCiRun) | **GET** /api/v1/projects/{project_id}/ci/runs/{run_id} | Get ci run |
| [**ingestCiRun**](CiReportApi.md#ingestCiRun) | **POST** /api/v1/projects/{project_id}/ci/runs/{run_id}/ingest | Ingest ci run |
| [**listCiTokens**](CiReportApi.md#listCiTokens) | **GET** /api/v1/projects/{project_id}/ci-tokens | List ci tokens |
| [**openCiRun**](CiReportApi.md#openCiRun) | **POST** /api/v1/projects/{project_id}/ci/runs | Open ci run |
| [**postCiResults**](CiReportApi.md#postCiResults) | **POST** /api/v1/projects/{project_id}/ci/runs/{run_id}/results | Post ci results |
| [**revokeCiToken**](CiReportApi.md#revokeCiToken) | **DELETE** /api/v1/projects/{project_id}/ci-tokens/{token_id} | Revoke ci token |
| [**startCiRun**](CiReportApi.md#startCiRun) | **POST** /api/v1/projects/{project_id}/ci/runs/{run_id}/start | Start ci run |


<a id="closeCiRun"></a>
# **closeCiRun**
> TestRun closeCiRun(projectId, runId, closeCiRunRequest)

Close ci run

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiReportApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiReportApi apiInstance = new CiReportApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    CloseCiRunRequest closeCiRunRequest = new CloseCiRunRequest(); // CloseCiRunRequest | 
    try {
      TestRun result = apiInstance.closeCiRun(projectId, runId, closeCiRunRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiReportApi#closeCiRun");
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
| **closeCiRunRequest** | [**CloseCiRunRequest**](CloseCiRunRequest.md)|  | |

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

<a id="createCiToken"></a>
# **createCiToken**
> CreateProjectCiTokenResponse createCiToken(projectId, createProjectCiToken)

Create ci token

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiReportApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiReportApi apiInstance = new CiReportApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    CreateProjectCiToken createProjectCiToken = new CreateProjectCiToken(); // CreateProjectCiToken | 
    try {
      CreateProjectCiTokenResponse result = apiInstance.createCiToken(projectId, createProjectCiToken);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiReportApi#createCiToken");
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
| **createProjectCiToken** | [**CreateProjectCiToken**](CreateProjectCiToken.md)|  | |

### Return type

[**CreateProjectCiTokenResponse**](CreateProjectCiTokenResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="getCiRun"></a>
# **getCiRun**
> TestRun getCiRun(projectId, runId)

Get ci run

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiReportApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiReportApi apiInstance = new CiReportApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    try {
      TestRun result = apiInstance.getCiRun(projectId, runId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiReportApi#getCiRun");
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
| **200** | OK |  -  |

<a id="ingestCiRun"></a>
# **ingestCiRun**
> CiRunResultsResponse ingestCiRun(projectId, runId, ingestRequest)

Ingest ci run

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiReportApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiReportApi apiInstance = new CiReportApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    IngestRequest ingestRequest = new IngestRequest(); // IngestRequest | 
    try {
      CiRunResultsResponse result = apiInstance.ingestCiRun(projectId, runId, ingestRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiReportApi#ingestCiRun");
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
| **ingestRequest** | [**IngestRequest**](IngestRequest.md)|  | |

### Return type

[**CiRunResultsResponse**](CiRunResultsResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listCiTokens"></a>
# **listCiTokens**
> List&lt;ProjectCiTokenPublic&gt; listCiTokens(projectId)

List ci tokens

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiReportApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiReportApi apiInstance = new CiReportApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    try {
      List<ProjectCiTokenPublic> result = apiInstance.listCiTokens(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiReportApi#listCiTokens");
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

[**List&lt;ProjectCiTokenPublic&gt;**](ProjectCiTokenPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="openCiRun"></a>
# **openCiRun**
> OpenCiRunResponse openCiRun(projectId, openCiRunRequest)

Open ci run

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiReportApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiReportApi apiInstance = new CiReportApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    OpenCiRunRequest openCiRunRequest = new OpenCiRunRequest(); // OpenCiRunRequest | 
    try {
      OpenCiRunResponse result = apiInstance.openCiRun(projectId, openCiRunRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiReportApi#openCiRun");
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
| **openCiRunRequest** | [**OpenCiRunRequest**](OpenCiRunRequest.md)|  | |

### Return type

[**OpenCiRunResponse**](OpenCiRunResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="postCiResults"></a>
# **postCiResults**
> CiRunResultsResponse postCiResults(projectId, runId, bulkResultsRequest)

Post ci results

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiReportApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiReportApi apiInstance = new CiReportApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    BulkResultsRequest bulkResultsRequest = new BulkResultsRequest(); // BulkResultsRequest | 
    try {
      CiRunResultsResponse result = apiInstance.postCiResults(projectId, runId, bulkResultsRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiReportApi#postCiResults");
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
| **bulkResultsRequest** | [**BulkResultsRequest**](BulkResultsRequest.md)|  | |

### Return type

[**CiRunResultsResponse**](CiRunResultsResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="revokeCiToken"></a>
# **revokeCiToken**
> revokeCiToken(projectId, tokenId)

Revoke ci token

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiReportApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiReportApi apiInstance = new CiReportApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID tokenId = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.revokeCiToken(projectId, tokenId);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiReportApi#revokeCiToken");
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
| **tokenId** | **UUID**|  | |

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
| **204** | Revoked |  -  |

<a id="startCiRun"></a>
# **startCiRun**
> TestRun startCiRun(projectId, runId, startCiRunRequest)

Start ci run

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiReportApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiReportApi apiInstance = new CiReportApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    StartCiRunRequest startCiRunRequest = new StartCiRunRequest(); // StartCiRunRequest | 
    try {
      TestRun result = apiInstance.startCiRun(projectId, runId, startCiRunRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiReportApi#startCiRun");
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
| **startCiRunRequest** | [**StartCiRunRequest**](StartCiRunRequest.md)|  | |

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

