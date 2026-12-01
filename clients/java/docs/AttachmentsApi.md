# AttachmentsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createAttachment**](AttachmentsApi.md#createAttachment) | **POST** /api/v1/projects/{project_id}/attachments | Create attachment |
| [**deleteAttachment**](AttachmentsApi.md#deleteAttachment) | **DELETE** /api/v1/projects/{project_id}/attachments/{attachment_id} | Delete attachment |
| [**downloadAttachment**](AttachmentsApi.md#downloadAttachment) | **GET** /api/v1/projects/{project_id}/attachments/{attachment_id} | Download attachment |
| [**listAttachments**](AttachmentsApi.md#listAttachments) | **GET** /api/v1/projects/{project_id}/attachments | List attachments |


<a id="createAttachment"></a>
# **createAttachment**
> AttachmentMeta createAttachment(projectId, createAttachment)

Create attachment

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AttachmentsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AttachmentsApi apiInstance = new AttachmentsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    CreateAttachment createAttachment = new CreateAttachment(); // CreateAttachment | 
    try {
      AttachmentMeta result = apiInstance.createAttachment(projectId, createAttachment);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AttachmentsApi#createAttachment");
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
| **createAttachment** | [**CreateAttachment**](CreateAttachment.md)|  | |

### Return type

[**AttachmentMeta**](AttachmentMeta.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created |  -  |

<a id="deleteAttachment"></a>
# **deleteAttachment**
> deleteAttachment(projectId, attachmentId)

Delete attachment

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AttachmentsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AttachmentsApi apiInstance = new AttachmentsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID attachmentId = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.deleteAttachment(projectId, attachmentId);
    } catch (ApiException e) {
      System.err.println("Exception when calling AttachmentsApi#deleteAttachment");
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
| **attachmentId** | **UUID**|  | |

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

<a id="downloadAttachment"></a>
# **downloadAttachment**
> downloadAttachment(projectId, attachmentId)

Download attachment

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AttachmentsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AttachmentsApi apiInstance = new AttachmentsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID attachmentId = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.downloadAttachment(projectId, attachmentId);
    } catch (ApiException e) {
      System.err.println("Exception when calling AttachmentsApi#downloadAttachment");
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
| **attachmentId** | **UUID**|  | |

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
| **200** | Raw file bytes |  -  |

<a id="listAttachments"></a>
# **listAttachments**
> List&lt;AttachmentMeta&gt; listAttachments(projectId, entityType, entityId)

List attachments

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AttachmentsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AttachmentsApi apiInstance = new AttachmentsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String entityType = "entityType_example"; // String | 
    UUID entityId = UUID.randomUUID(); // UUID | 
    try {
      List<AttachmentMeta> result = apiInstance.listAttachments(projectId, entityType, entityId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AttachmentsApi#listAttachments");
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
| **entityType** | **String**|  | [optional] |
| **entityId** | **UUID**|  | [optional] |

### Return type

[**List&lt;AttachmentMeta&gt;**](AttachmentMeta.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Attachments |  -  |

