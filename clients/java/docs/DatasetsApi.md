# DatasetsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**bindCaseDataset**](DatasetsApi.md#bindCaseDataset) | **PUT** /api/v1/projects/{project_id}/cases/{case_id}/dataset | Bind case dataset |
| [**createDataset**](DatasetsApi.md#createDataset) | **POST** /api/v1/projects/{project_id}/datasets | Create dataset |
| [**deleteDataset**](DatasetsApi.md#deleteDataset) | **DELETE** /api/v1/projects/{project_id}/datasets/{dataset_id} | Delete dataset |
| [**getCaseDataset**](DatasetsApi.md#getCaseDataset) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/dataset | Get case dataset |
| [**getDataset**](DatasetsApi.md#getDataset) | **GET** /api/v1/projects/{project_id}/datasets/{dataset_id} | Get dataset |
| [**listDatasets**](DatasetsApi.md#listDatasets) | **GET** /api/v1/projects/{project_id}/datasets | List datasets |
| [**unbindCaseDataset**](DatasetsApi.md#unbindCaseDataset) | **DELETE** /api/v1/projects/{project_id}/cases/{case_id}/dataset | Unbind case dataset |
| [**updateDataset**](DatasetsApi.md#updateDataset) | **PUT** /api/v1/projects/{project_id}/datasets/{dataset_id} | Update dataset |


<a id="bindCaseDataset"></a>
# **bindCaseDataset**
> CaseDatasetBinding bindCaseDataset(projectId, caseId, bindCaseDataset)

Bind case dataset

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DatasetsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DatasetsApi apiInstance = new DatasetsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID caseId = UUID.randomUUID(); // UUID | 
    BindCaseDataset bindCaseDataset = new BindCaseDataset(); // BindCaseDataset | 
    try {
      CaseDatasetBinding result = apiInstance.bindCaseDataset(projectId, caseId, bindCaseDataset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling DatasetsApi#bindCaseDataset");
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
| **bindCaseDataset** | [**BindCaseDataset**](BindCaseDataset.md)|  | |

### Return type

[**CaseDatasetBinding**](CaseDatasetBinding.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Bound |  -  |

<a id="createDataset"></a>
# **createDataset**
> DatasetDetail createDataset(projectId, createDataset)

Create dataset

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DatasetsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DatasetsApi apiInstance = new DatasetsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    CreateDataset createDataset = new CreateDataset(); // CreateDataset | 
    try {
      DatasetDetail result = apiInstance.createDataset(projectId, createDataset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling DatasetsApi#createDataset");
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
| **createDataset** | [**CreateDataset**](CreateDataset.md)|  | |

### Return type

[**DatasetDetail**](DatasetDetail.md)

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

<a id="deleteDataset"></a>
# **deleteDataset**
> deleteDataset(projectId, datasetId)

Delete dataset

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DatasetsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DatasetsApi apiInstance = new DatasetsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID datasetId = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.deleteDataset(projectId, datasetId);
    } catch (ApiException e) {
      System.err.println("Exception when calling DatasetsApi#deleteDataset");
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
| **datasetId** | **UUID**|  | |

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

<a id="getCaseDataset"></a>
# **getCaseDataset**
> CaseDatasetBinding getCaseDataset(projectId, caseId)

Get case dataset

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DatasetsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DatasetsApi apiInstance = new DatasetsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID caseId = UUID.randomUUID(); // UUID | 
    try {
      CaseDatasetBinding result = apiInstance.getCaseDataset(projectId, caseId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling DatasetsApi#getCaseDataset");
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

### Return type

[**CaseDatasetBinding**](CaseDatasetBinding.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Case dataset binding |  -  |

<a id="getDataset"></a>
# **getDataset**
> DatasetDetail getDataset(projectId, datasetId)

Get dataset

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DatasetsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DatasetsApi apiInstance = new DatasetsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID datasetId = UUID.randomUUID(); // UUID | 
    try {
      DatasetDetail result = apiInstance.getDataset(projectId, datasetId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling DatasetsApi#getDataset");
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
| **datasetId** | **UUID**|  | |

### Return type

[**DatasetDetail**](DatasetDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Dataset with parameters and rows |  -  |

<a id="listDatasets"></a>
# **listDatasets**
> List&lt;DatasetSummary&gt; listDatasets(projectId)

List datasets

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DatasetsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DatasetsApi apiInstance = new DatasetsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    try {
      List<DatasetSummary> result = apiInstance.listDatasets(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling DatasetsApi#listDatasets");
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

[**List&lt;DatasetSummary&gt;**](DatasetSummary.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Datasets with usage counts |  -  |

<a id="unbindCaseDataset"></a>
# **unbindCaseDataset**
> unbindCaseDataset(projectId, caseId)

Unbind case dataset

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DatasetsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DatasetsApi apiInstance = new DatasetsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID caseId = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.unbindCaseDataset(projectId, caseId);
    } catch (ApiException e) {
      System.err.println("Exception when calling DatasetsApi#unbindCaseDataset");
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
| **204** | Unbound |  -  |

<a id="updateDataset"></a>
# **updateDataset**
> DatasetDetail updateDataset(projectId, datasetId, updateDataset)

Update dataset

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DatasetsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DatasetsApi apiInstance = new DatasetsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID datasetId = UUID.randomUUID(); // UUID | 
    UpdateDataset updateDataset = new UpdateDataset(); // UpdateDataset | 
    try {
      DatasetDetail result = apiInstance.updateDataset(projectId, datasetId, updateDataset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling DatasetsApi#updateDataset");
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
| **datasetId** | **UUID**|  | |
| **updateDataset** | [**UpdateDataset**](UpdateDataset.md)|  | |

### Return type

[**DatasetDetail**](DatasetDetail.md)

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

