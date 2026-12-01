# IngestApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**bulkResults**](IngestApi.md#bulkResults) | **POST** /api/v1/runs/{id}/results:bulk | Bulk results |
| [**ingest**](IngestApi.md#ingest) | **POST** /api/v1/runs/{id}/ingest | Ingest |
| [**pipelineIngest**](IngestApi.md#pipelineIngest) | **POST** /api/v1/projects/{project_id}/ingest | Pipeline ingest |


<a id="bulkResults"></a>
# **bulkResults**
> BulkResultsResponse bulkResults(id, bulkResultsRequest)

Bulk results

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.IngestApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    IngestApi apiInstance = new IngestApi(defaultClient);
    String id = "id_example"; // String | Run UUID, display_id, or slug
    BulkResultsRequest bulkResultsRequest = new BulkResultsRequest(); // BulkResultsRequest | 
    try {
      BulkResultsResponse result = apiInstance.bulkResults(id, bulkResultsRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling IngestApi#bulkResults");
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
| **bulkResultsRequest** | [**BulkResultsRequest**](BulkResultsRequest.md)|  | |

### Return type

[**BulkResultsResponse**](BulkResultsResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Bulk insert summary |  -  |

<a id="ingest"></a>
# **ingest**
> IngestResponse ingest(id, ingestRequest)

Ingest

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.IngestApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    IngestApi apiInstance = new IngestApi(defaultClient);
    String id = "id_example"; // String | Run UUID, display_id, or slug
    IngestRequest ingestRequest = new IngestRequest(); // IngestRequest | 
    try {
      IngestResponse result = apiInstance.ingest(id, ingestRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling IngestApi#ingest");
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
| **ingestRequest** | [**IngestRequest**](IngestRequest.md)|  | |

### Return type

[**IngestResponse**](IngestResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Ingest summary |  -  |

<a id="pipelineIngest"></a>
# **pipelineIngest**
> PipelineIngestResponse pipelineIngest(projectId, pipelineIngestRequest)

Pipeline ingest

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.IngestApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    IngestApi apiInstance = new IngestApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    PipelineIngestRequest pipelineIngestRequest = new PipelineIngestRequest(); // PipelineIngestRequest | 
    try {
      PipelineIngestResponse result = apiInstance.pipelineIngest(projectId, pipelineIngestRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling IngestApi#pipelineIngest");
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
| **pipelineIngestRequest** | [**PipelineIngestRequest**](PipelineIngestRequest.md)|  | |

### Return type

[**PipelineIngestResponse**](PipelineIngestResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Pipeline ingest |  -  |

