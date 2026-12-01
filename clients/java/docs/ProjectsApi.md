# ProjectsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createProject**](ProjectsApi.md#createProject) | **POST** /api/v1/projects | Create project |
| [**deleteProject**](ProjectsApi.md#deleteProject) | **DELETE** /api/v1/projects/{id} | Delete project |
| [**getProject**](ProjectsApi.md#getProject) | **GET** /api/v1/projects/{id} | Get project |
| [**listProjects**](ProjectsApi.md#listProjects) | **GET** /api/v1/projects | List projects |
| [**updateProject**](ProjectsApi.md#updateProject) | **PUT** /api/v1/projects/{id} | Update project |


<a id="createProject"></a>
# **createProject**
> Project createProject(createProject)

Create project

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ProjectsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");

    ProjectsApi apiInstance = new ProjectsApi(defaultClient);
    CreateProject createProject = new CreateProject(); // CreateProject | 
    try {
      Project result = apiInstance.createProject(createProject);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ProjectsApi#createProject");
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
| **createProject** | [**CreateProject**](CreateProject.md)|  | |

### Return type

[**Project**](Project.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created project |  -  |
| **400** | Bad request (RFC 9457 problem+json) |  -  |
| **409** | Conflict (RFC 9457 problem+json) |  -  |

<a id="deleteProject"></a>
# **deleteProject**
> deleteProject(id)

Delete project

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ProjectsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");

    ProjectsApi apiInstance = new ProjectsApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | Project id
    try {
      apiInstance.deleteProject(id);
    } catch (ApiException e) {
      System.err.println("Exception when calling ProjectsApi#deleteProject");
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
| **id** | **UUID**| Project id | |

### Return type

null (empty response body)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **204** | Deleted |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |

<a id="getProject"></a>
# **getProject**
> Project getProject(id)

Get project

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ProjectsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");

    ProjectsApi apiInstance = new ProjectsApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | Project id
    try {
      Project result = apiInstance.getProject(id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ProjectsApi#getProject");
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
| **id** | **UUID**| Project id | |

### Return type

[**Project**](Project.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Project |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |

<a id="listProjects"></a>
# **listProjects**
> List&lt;Project&gt; listProjects()

List projects

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ProjectsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");

    ProjectsApi apiInstance = new ProjectsApi(defaultClient);
    try {
      List<Project> result = apiInstance.listProjects();
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ProjectsApi#listProjects");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters
This endpoint does not need any parameter.

### Return type

[**List&lt;Project&gt;**](Project.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | List projects |  -  |

<a id="updateProject"></a>
# **updateProject**
> Project updateProject(id, updateProject)

Update project

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ProjectsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");

    ProjectsApi apiInstance = new ProjectsApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | Project id
    UpdateProject updateProject = new UpdateProject(); // UpdateProject | 
    try {
      Project result = apiInstance.updateProject(id, updateProject);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ProjectsApi#updateProject");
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
| **id** | **UUID**| Project id | |
| **updateProject** | [**UpdateProject**](UpdateProject.md)|  | |

### Return type

[**Project**](Project.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated project |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |

