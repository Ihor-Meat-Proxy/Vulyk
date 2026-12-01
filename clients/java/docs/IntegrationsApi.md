# IntegrationsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createDefect**](IntegrationsApi.md#createDefect) | **POST** /api/v1/projects/{project_id}/defects | Create defect |
| [**createIntegrationProjectsIntegrations**](IntegrationsApi.md#createIntegrationProjectsIntegrations) | **POST** /api/v1/projects/{project_id}/integrations | Create integration |
| [**deleteIntegrationProjectsIntegrations**](IntegrationsApi.md#deleteIntegrationProjectsIntegrations) | **DELETE** /api/v1/projects/{project_id}/integrations/{id} | Delete integration |
| [**getIntegration**](IntegrationsApi.md#getIntegration) | **GET** /api/v1/projects/{project_id}/integrations/{id} | Get integration |
| [**importRemoteRequirements**](IntegrationsApi.md#importRemoteRequirements) | **POST** /api/v1/projects/{project_id}/integrations/{id}/requirements:import | Import remote requirements |
| [**listDefects**](IntegrationsApi.md#listDefects) | **GET** /api/v1/projects/{project_id}/defects | List defects |
| [**listIntegrationsProjectsIntegrations**](IntegrationsApi.md#listIntegrationsProjectsIntegrations) | **GET** /api/v1/projects/{project_id}/integrations | List integrations |
| [**searchRemoteRequirements**](IntegrationsApi.md#searchRemoteRequirements) | **GET** /api/v1/projects/{project_id}/integrations/{id}/requirements:search | Search remote requirements |
| [**updateIntegration**](IntegrationsApi.md#updateIntegration) | **PUT** /api/v1/projects/{project_id}/integrations/{id} | Update integration |


<a id="createDefect"></a>
# **createDefect**
> Defect createDefect(projectId, createDefectRequest)

Create defect

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.IntegrationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    IntegrationsApi apiInstance = new IntegrationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    CreateDefectRequest createDefectRequest = new CreateDefectRequest(); // CreateDefectRequest | 
    try {
      Defect result = apiInstance.createDefect(projectId, createDefectRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling IntegrationsApi#createDefect");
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
| **projectId** | **UUID**| Project id | |
| **createDefectRequest** | [**CreateDefectRequest**](CreateDefectRequest.md)|  | |

### Return type

[**Defect**](Defect.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="createIntegrationProjectsIntegrations"></a>
# **createIntegrationProjectsIntegrations**
> IntegrationPublic createIntegrationProjectsIntegrations(projectId, createIntegration)

Create integration

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.IntegrationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    IntegrationsApi apiInstance = new IntegrationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    CreateIntegration createIntegration = new CreateIntegration(); // CreateIntegration | 
    try {
      IntegrationPublic result = apiInstance.createIntegrationProjectsIntegrations(projectId, createIntegration);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling IntegrationsApi#createIntegrationProjectsIntegrations");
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
| **projectId** | **UUID**| Project id | |
| **createIntegration** | [**CreateIntegration**](CreateIntegration.md)|  | |

### Return type

[**IntegrationPublic**](IntegrationPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="deleteIntegrationProjectsIntegrations"></a>
# **deleteIntegrationProjectsIntegrations**
> deleteIntegrationProjectsIntegrations(projectId, id)

Delete integration

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.IntegrationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    IntegrationsApi apiInstance = new IntegrationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID id = UUID.randomUUID(); // UUID | Integration id
    try {
      apiInstance.deleteIntegrationProjectsIntegrations(projectId, id);
    } catch (ApiException e) {
      System.err.println("Exception when calling IntegrationsApi#deleteIntegrationProjectsIntegrations");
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
| **projectId** | **UUID**| Project id | |
| **id** | **UUID**| Integration id | |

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

<a id="getIntegration"></a>
# **getIntegration**
> IntegrationPublic getIntegration(projectId, id)

Get integration

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.IntegrationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    IntegrationsApi apiInstance = new IntegrationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID id = UUID.randomUUID(); // UUID | Integration id
    try {
      IntegrationPublic result = apiInstance.getIntegration(projectId, id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling IntegrationsApi#getIntegration");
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
| **projectId** | **UUID**| Project id | |
| **id** | **UUID**| Integration id | |

### Return type

[**IntegrationPublic**](IntegrationPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="importRemoteRequirements"></a>
# **importRemoteRequirements**
> List&lt;Requirement&gt; importRemoteRequirements(projectId, id)

Import remote requirements

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.IntegrationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    IntegrationsApi apiInstance = new IntegrationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID id = UUID.randomUUID(); // UUID | Integration id
    try {
      List<Requirement> result = apiInstance.importRemoteRequirements(projectId, id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling IntegrationsApi#importRemoteRequirements");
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
| **projectId** | **UUID**| Project id | |
| **id** | **UUID**| Integration id | |

### Return type

[**List&lt;Requirement&gt;**](Requirement.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listDefects"></a>
# **listDefects**
> List&lt;Defect&gt; listDefects(projectId)

List defects

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.IntegrationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    IntegrationsApi apiInstance = new IntegrationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      List<Defect> result = apiInstance.listDefects(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling IntegrationsApi#listDefects");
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
| **projectId** | **UUID**| Project id | |

### Return type

[**List&lt;Defect&gt;**](Defect.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listIntegrationsProjectsIntegrations"></a>
# **listIntegrationsProjectsIntegrations**
> List&lt;IntegrationPublic&gt; listIntegrationsProjectsIntegrations(projectId)

List integrations

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.IntegrationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    IntegrationsApi apiInstance = new IntegrationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      List<IntegrationPublic> result = apiInstance.listIntegrationsProjectsIntegrations(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling IntegrationsApi#listIntegrationsProjectsIntegrations");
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
| **projectId** | **UUID**| Project id | |

### Return type

[**List&lt;IntegrationPublic&gt;**](IntegrationPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="searchRemoteRequirements"></a>
# **searchRemoteRequirements**
> searchRemoteRequirements(projectId, id, q)

Search remote requirements

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.IntegrationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    IntegrationsApi apiInstance = new IntegrationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID id = UUID.randomUUID(); // UUID | Integration id
    String q = "q_example"; // String | Search query
    try {
      apiInstance.searchRemoteRequirements(projectId, id, q);
    } catch (ApiException e) {
      System.err.println("Exception when calling IntegrationsApi#searchRemoteRequirements");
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
| **projectId** | **UUID**| Project id | |
| **id** | **UUID**| Integration id | |
| **q** | **String**| Search query | [optional] |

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
| **200** | Remote requirements |  -  |

<a id="updateIntegration"></a>
# **updateIntegration**
> IntegrationPublic updateIntegration(projectId, id, updateIntegration)

Update integration

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.IntegrationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    IntegrationsApi apiInstance = new IntegrationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID id = UUID.randomUUID(); // UUID | Integration id
    UpdateIntegration updateIntegration = new UpdateIntegration(); // UpdateIntegration | 
    try {
      IntegrationPublic result = apiInstance.updateIntegration(projectId, id, updateIntegration);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling IntegrationsApi#updateIntegration");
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
| **projectId** | **UUID**| Project id | |
| **id** | **UUID**| Integration id | |
| **updateIntegration** | [**UpdateIntegration**](UpdateIntegration.md)|  | |

### Return type

[**IntegrationPublic**](IntegrationPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

