# DocumentsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createProjectDocument**](DocumentsApi.md#createProjectDocument) | **POST** /api/v1/projects/{project_id}/documents | Create project document |
| [**deleteProjectDocument**](DocumentsApi.md#deleteProjectDocument) | **DELETE** /api/v1/projects/{project_id}/documents/{document_id} | Delete project document |
| [**getProjectDocument**](DocumentsApi.md#getProjectDocument) | **GET** /api/v1/projects/{project_id}/documents/{document_id} | Get project document |
| [**listProjectDocuments**](DocumentsApi.md#listProjectDocuments) | **GET** /api/v1/projects/{project_id}/documents | List project documents |


<a id="createProjectDocument"></a>
# **createProjectDocument**
> ProjectDocument createProjectDocument(projectId, createProjectDocument)

Create project document

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DocumentsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DocumentsApi apiInstance = new DocumentsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    CreateProjectDocument createProjectDocument = new CreateProjectDocument(); // CreateProjectDocument | 
    try {
      ProjectDocument result = apiInstance.createProjectDocument(projectId, createProjectDocument);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling DocumentsApi#createProjectDocument");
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
| **createProjectDocument** | [**CreateProjectDocument**](CreateProjectDocument.md)|  | |

### Return type

[**ProjectDocument**](ProjectDocument.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="deleteProjectDocument"></a>
# **deleteProjectDocument**
> deleteProjectDocument(projectId, documentId)

Delete project document

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DocumentsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DocumentsApi apiInstance = new DocumentsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID documentId = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.deleteProjectDocument(projectId, documentId);
    } catch (ApiException e) {
      System.err.println("Exception when calling DocumentsApi#deleteProjectDocument");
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
| **documentId** | **UUID**|  | |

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

<a id="getProjectDocument"></a>
# **getProjectDocument**
> ProjectDocument getProjectDocument(projectId, documentId)

Get project document

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DocumentsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DocumentsApi apiInstance = new DocumentsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID documentId = UUID.randomUUID(); // UUID | 
    try {
      ProjectDocument result = apiInstance.getProjectDocument(projectId, documentId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling DocumentsApi#getProjectDocument");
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
| **documentId** | **UUID**|  | |

### Return type

[**ProjectDocument**](ProjectDocument.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listProjectDocuments"></a>
# **listProjectDocuments**
> List&lt;ProjectDocument&gt; listProjectDocuments(projectId)

List project documents

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.DocumentsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    DocumentsApi apiInstance = new DocumentsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    try {
      List<ProjectDocument> result = apiInstance.listProjectDocuments(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling DocumentsApi#listProjectDocuments");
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

[**List&lt;ProjectDocument&gt;**](ProjectDocument.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

