# RequirementsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createRequirement**](RequirementsApi.md#createRequirement) | **POST** /api/v1/projects/{project_id}/requirements | Create requirement |
| [**createRequirementFolder**](RequirementsApi.md#createRequirementFolder) | **POST** /api/v1/projects/{project_id}/requirement-folders | Create requirement folder |
| [**deleteRequirement**](RequirementsApi.md#deleteRequirement) | **DELETE** /api/v1/projects/{project_id}/requirements/{id} | Delete requirement |
| [**deleteRequirementFolder**](RequirementsApi.md#deleteRequirementFolder) | **DELETE** /api/v1/projects/{project_id}/requirement-folders/{folder_id} | Delete requirement folder |
| [**getRequirement**](RequirementsApi.md#getRequirement) | **GET** /api/v1/projects/{project_id}/requirements/{id} | Get requirement |
| [**getRequirementFolder**](RequirementsApi.md#getRequirementFolder) | **GET** /api/v1/projects/{project_id}/requirement-folders/{folder_id} | Get requirement folder |
| [**linkCase**](RequirementsApi.md#linkCase) | **POST** /api/v1/projects/{project_id}/requirements:link | Link case |
| [**listCaseRequirements**](RequirementsApi.md#listCaseRequirements) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/requirements | List case requirements |
| [**listRequirementFolders**](RequirementsApi.md#listRequirementFolders) | **GET** /api/v1/projects/{project_id}/requirement-folders | List requirement folders |
| [**listRequirements**](RequirementsApi.md#listRequirements) | **GET** /api/v1/projects/{project_id}/requirements | List requirements |
| [**setRequirementCustomFields**](RequirementsApi.md#setRequirementCustomFields) | **POST** /api/v1/projects/{project_id}/requirements/{id}/custom-fields | Set requirement custom fields |
| [**unlinkCase**](RequirementsApi.md#unlinkCase) | **POST** /api/v1/projects/{project_id}/requirements:unlink | Unlink case |
| [**updateRequirement**](RequirementsApi.md#updateRequirement) | **PUT** /api/v1/projects/{project_id}/requirements/{id} | Update requirement |
| [**updateRequirementFolder**](RequirementsApi.md#updateRequirementFolder) | **PUT** /api/v1/projects/{project_id}/requirement-folders/{folder_id} | Update requirement folder |


<a id="createRequirement"></a>
# **createRequirement**
> Requirement createRequirement(projectId, createRequirement)

Create requirement

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RequirementsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RequirementsApi apiInstance = new RequirementsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    CreateRequirement createRequirement = new CreateRequirement(); // CreateRequirement | 
    try {
      Requirement result = apiInstance.createRequirement(projectId, createRequirement);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RequirementsApi#createRequirement");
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
| **createRequirement** | [**CreateRequirement**](CreateRequirement.md)|  | |

### Return type

[**Requirement**](Requirement.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created |  -  |

<a id="createRequirementFolder"></a>
# **createRequirementFolder**
> RequirementFolder createRequirementFolder(projectId, createRequirementFolder)

Create requirement folder

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RequirementsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RequirementsApi apiInstance = new RequirementsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    CreateRequirementFolder createRequirementFolder = new CreateRequirementFolder(); // CreateRequirementFolder | 
    try {
      RequirementFolder result = apiInstance.createRequirementFolder(projectId, createRequirementFolder);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RequirementsApi#createRequirementFolder");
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
| **createRequirementFolder** | [**CreateRequirementFolder**](CreateRequirementFolder.md)|  | |

### Return type

[**RequirementFolder**](RequirementFolder.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="deleteRequirement"></a>
# **deleteRequirement**
> deleteRequirement(projectId, id)

Delete requirement

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RequirementsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RequirementsApi apiInstance = new RequirementsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID id = UUID.randomUUID(); // UUID | Requirement id
    try {
      apiInstance.deleteRequirement(projectId, id);
    } catch (ApiException e) {
      System.err.println("Exception when calling RequirementsApi#deleteRequirement");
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
| **id** | **UUID**| Requirement id | |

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

<a id="deleteRequirementFolder"></a>
# **deleteRequirementFolder**
> deleteRequirementFolder(projectId, folderId, onNonempty)

Delete requirement folder

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RequirementsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RequirementsApi apiInstance = new RequirementsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID folderId = UUID.randomUUID(); // UUID | Requirement folder id
    String onNonempty = "onNonempty_example"; // String | move_to_parent (default) or delete_requirements
    try {
      apiInstance.deleteRequirementFolder(projectId, folderId, onNonempty);
    } catch (ApiException e) {
      System.err.println("Exception when calling RequirementsApi#deleteRequirementFolder");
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
| **folderId** | **UUID**| Requirement folder id | |
| **onNonempty** | **String**| move_to_parent (default) or delete_requirements | [optional] |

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

<a id="getRequirement"></a>
# **getRequirement**
> Requirement getRequirement(projectId, id)

Get requirement

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RequirementsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RequirementsApi apiInstance = new RequirementsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID id = UUID.randomUUID(); // UUID | Requirement id
    try {
      Requirement result = apiInstance.getRequirement(projectId, id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RequirementsApi#getRequirement");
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
| **id** | **UUID**| Requirement id | |

### Return type

[**Requirement**](Requirement.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |

<a id="getRequirementFolder"></a>
# **getRequirementFolder**
> RequirementFolder getRequirementFolder(projectId, folderId)

Get requirement folder

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RequirementsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RequirementsApi apiInstance = new RequirementsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID folderId = UUID.randomUUID(); // UUID | Requirement folder id
    try {
      RequirementFolder result = apiInstance.getRequirementFolder(projectId, folderId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RequirementsApi#getRequirementFolder");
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
| **folderId** | **UUID**| Requirement folder id | |

### Return type

[**RequirementFolder**](RequirementFolder.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |

<a id="linkCase"></a>
# **linkCase**
> CaseRequirementLink linkCase(projectId, linkCaseRequirement)

Link case

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RequirementsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RequirementsApi apiInstance = new RequirementsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    LinkCaseRequirement linkCaseRequirement = new LinkCaseRequirement(); // LinkCaseRequirement | 
    try {
      CaseRequirementLink result = apiInstance.linkCase(projectId, linkCaseRequirement);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RequirementsApi#linkCase");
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
| **linkCaseRequirement** | [**LinkCaseRequirement**](LinkCaseRequirement.md)|  | |

### Return type

[**CaseRequirementLink**](CaseRequirementLink.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listCaseRequirements"></a>
# **listCaseRequirements**
> List&lt;Requirement&gt; listCaseRequirements(projectId, caseId)

List case requirements

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RequirementsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RequirementsApi apiInstance = new RequirementsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID caseId = UUID.randomUUID(); // UUID | Case id
    try {
      List<Requirement> result = apiInstance.listCaseRequirements(projectId, caseId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RequirementsApi#listCaseRequirements");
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
| **caseId** | **UUID**| Case id | |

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

<a id="listRequirementFolders"></a>
# **listRequirementFolders**
> List&lt;RequirementFolder&gt; listRequirementFolders(projectId)

List requirement folders

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RequirementsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RequirementsApi apiInstance = new RequirementsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      List<RequirementFolder> result = apiInstance.listRequirementFolders(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RequirementsApi#listRequirementFolders");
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

[**List&lt;RequirementFolder&gt;**](RequirementFolder.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | List requirement folders with recursive requirement_count |  -  |

<a id="listRequirements"></a>
# **listRequirements**
> List&lt;Requirement&gt; listRequirements(projectId, q)

List requirements

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RequirementsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RequirementsApi apiInstance = new RequirementsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    String q = "q_example"; // String | Title search
    try {
      List<Requirement> result = apiInstance.listRequirements(projectId, q);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RequirementsApi#listRequirements");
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
| **q** | **String**| Title search | [optional] |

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
| **200** | List requirements |  -  |

<a id="setRequirementCustomFields"></a>
# **setRequirementCustomFields**
> Requirement setRequirementCustomFields(projectId, id, setCustomFieldValue)

Set requirement custom fields

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RequirementsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RequirementsApi apiInstance = new RequirementsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID id = UUID.randomUUID(); // UUID | 
    List<SetCustomFieldValue> setCustomFieldValue = Arrays.asList(); // List<SetCustomFieldValue> | 
    try {
      Requirement result = apiInstance.setRequirementCustomFields(projectId, id, setCustomFieldValue);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RequirementsApi#setRequirementCustomFields");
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
| **id** | **UUID**|  | |
| **setCustomFieldValue** | [**List&lt;SetCustomFieldValue&gt;**](SetCustomFieldValue.md)|  | |

### Return type

[**Requirement**](Requirement.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="unlinkCase"></a>
# **unlinkCase**
> unlinkCase(projectId, linkCaseRequirement)

Unlink case

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RequirementsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RequirementsApi apiInstance = new RequirementsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    LinkCaseRequirement linkCaseRequirement = new LinkCaseRequirement(); // LinkCaseRequirement | 
    try {
      apiInstance.unlinkCase(projectId, linkCaseRequirement);
    } catch (ApiException e) {
      System.err.println("Exception when calling RequirementsApi#unlinkCase");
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
| **linkCaseRequirement** | [**LinkCaseRequirement**](LinkCaseRequirement.md)|  | |

### Return type

null (empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: Not defined

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **204** | Unlinked |  -  |

<a id="updateRequirement"></a>
# **updateRequirement**
> Requirement updateRequirement(projectId, id, updateRequirement)

Update requirement

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RequirementsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RequirementsApi apiInstance = new RequirementsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID id = UUID.randomUUID(); // UUID | Requirement id
    UpdateRequirement updateRequirement = new UpdateRequirement(); // UpdateRequirement | 
    try {
      Requirement result = apiInstance.updateRequirement(projectId, id, updateRequirement);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RequirementsApi#updateRequirement");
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
| **id** | **UUID**| Requirement id | |
| **updateRequirement** | [**UpdateRequirement**](UpdateRequirement.md)|  | |

### Return type

[**Requirement**](Requirement.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="updateRequirementFolder"></a>
# **updateRequirementFolder**
> RequirementFolder updateRequirementFolder(projectId, folderId, updateRequirementFolder)

Update requirement folder

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.RequirementsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    RequirementsApi apiInstance = new RequirementsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID folderId = UUID.randomUUID(); // UUID | Requirement folder id
    UpdateRequirementFolder updateRequirementFolder = new UpdateRequirementFolder(); // UpdateRequirementFolder | 
    try {
      RequirementFolder result = apiInstance.updateRequirementFolder(projectId, folderId, updateRequirementFolder);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling RequirementsApi#updateRequirementFolder");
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
| **folderId** | **UUID**| Requirement folder id | |
| **updateRequirementFolder** | [**UpdateRequirementFolder**](UpdateRequirementFolder.md)|  | |

### Return type

[**RequirementFolder**](RequirementFolder.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated requirement folder |  -  |

