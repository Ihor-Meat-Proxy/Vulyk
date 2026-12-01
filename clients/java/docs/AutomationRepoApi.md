# AutomationRepoApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createRepo**](AutomationRepoApi.md#createRepo) | **POST** /api/v1/automation-repos | Create repo |
| [**deleteRepo**](AutomationRepoApi.md#deleteRepo) | **DELETE** /api/v1/projects/{project_id}/automation-repo | Delete repo |
| [**deleteRepoById**](AutomationRepoApi.md#deleteRepoById) | **DELETE** /api/v1/automation-repos/{id} | Delete repo by id |
| [**getRepo**](AutomationRepoApi.md#getRepo) | **GET** /api/v1/projects/{project_id}/automation-repo | Get repo |
| [**getRepoById**](AutomationRepoApi.md#getRepoById) | **GET** /api/v1/automation-repos/{id} | Get repo by id |
| [**listBranchesPreview**](AutomationRepoApi.md#listBranchesPreview) | **POST** /api/v1/automation-repos/branches | List branches preview |
| [**listProjectRepos**](AutomationRepoApi.md#listProjectRepos) | **GET** /api/v1/projects/{project_id}/automation-repos | List project repos |
| [**listRepoBranches**](AutomationRepoApi.md#listRepoBranches) | **GET** /api/v1/automation-repos/{id}/branches | List repo branches |
| [**listRepoPulls**](AutomationRepoApi.md#listRepoPulls) | **GET** /api/v1/automation-repos/{id}/pulls | List repo pulls |
| [**listRepos**](AutomationRepoApi.md#listRepos) | **GET** /api/v1/automation-repos | List repos |
| [**reindexRepo**](AutomationRepoApi.md#reindexRepo) | **POST** /api/v1/projects/{project_id}/automation-repo/reindex | Reindex repo |
| [**reindexRepoById**](AutomationRepoApi.md#reindexRepoById) | **POST** /api/v1/automation-repos/{id}/reindex | Reindex repo by id |
| [**setProjectDefaultRepo**](AutomationRepoApi.md#setProjectDefaultRepo) | **PUT** /api/v1/projects/{project_id}/automation-repos/default | Set project default repo |
| [**setRepoProjects**](AutomationRepoApi.md#setRepoProjects) | **PUT** /api/v1/automation-repos/{id}/projects | Set repo projects |
| [**testRepo**](AutomationRepoApi.md#testRepo) | **POST** /api/v1/projects/{project_id}/automation-repo/test | Test repo |
| [**testRepoById**](AutomationRepoApi.md#testRepoById) | **POST** /api/v1/automation-repos/{id}/test | Test repo by id |
| [**testRepoPreview**](AutomationRepoApi.md#testRepoPreview) | **POST** /api/v1/automation-repos/test | Test repo preview |
| [**updateRepo**](AutomationRepoApi.md#updateRepo) | **PATCH** /api/v1/automation-repos/{id} | Update repo |
| [**upsertRepo**](AutomationRepoApi.md#upsertRepo) | **PUT** /api/v1/projects/{project_id}/automation-repo | Upsert repo |


<a id="createRepo"></a>
# **createRepo**
> AutomationRepoPublic createRepo(createAutomationRepo)

Create repo

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    CreateAutomationRepo createAutomationRepo = new CreateAutomationRepo(); // CreateAutomationRepo | 
    try {
      AutomationRepoPublic result = apiInstance.createRepo(createAutomationRepo);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#createRepo");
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
| **createAutomationRepo** | [**CreateAutomationRepo**](CreateAutomationRepo.md)|  | |

### Return type

[**AutomationRepoPublic**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="deleteRepo"></a>
# **deleteRepo**
> deleteRepo(projectId)

Delete repo

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      apiInstance.deleteRepo(projectId);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#deleteRepo");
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

<a id="deleteRepoById"></a>
# **deleteRepoById**
> deleteRepoById(id)

Delete repo by id

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.deleteRepoById(id);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#deleteRepoById");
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
| **id** | **UUID**|  | |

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

<a id="getRepo"></a>
# **getRepo**
> AutomationRepoPublic getRepo(projectId)

Get repo

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      AutomationRepoPublic result = apiInstance.getRepo(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#getRepo");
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

[**AutomationRepoPublic**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Configured repo, or null when none |  -  |

<a id="getRepoById"></a>
# **getRepoById**
> AutomationRepoPublic getRepoById(id)

Get repo by id

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | 
    try {
      AutomationRepoPublic result = apiInstance.getRepoById(id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#getRepoById");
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
| **id** | **UUID**|  | |

### Return type

[**AutomationRepoPublic**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listBranchesPreview"></a>
# **listBranchesPreview**
> AutomationRepoBranchesResponse listBranchesPreview(listBranchesBody)

List branches preview

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    ListBranchesBody listBranchesBody = new ListBranchesBody(); // ListBranchesBody | 
    try {
      AutomationRepoBranchesResponse result = apiInstance.listBranchesPreview(listBranchesBody);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#listBranchesPreview");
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
| **listBranchesBody** | [**ListBranchesBody**](ListBranchesBody.md)|  | |

### Return type

[**AutomationRepoBranchesResponse**](AutomationRepoBranchesResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listProjectRepos"></a>
# **listProjectRepos**
> List&lt;AutomationRepoPublic&gt; listProjectRepos(projectId)

List project repos

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    try {
      List<AutomationRepoPublic> result = apiInstance.listProjectRepos(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#listProjectRepos");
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

[**List&lt;AutomationRepoPublic&gt;**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listRepoBranches"></a>
# **listRepoBranches**
> AutomationRepoBranchesResponse listRepoBranches(id)

List repo branches

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | 
    try {
      AutomationRepoBranchesResponse result = apiInstance.listRepoBranches(id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#listRepoBranches");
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
| **id** | **UUID**|  | |

### Return type

[**AutomationRepoBranchesResponse**](AutomationRepoBranchesResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listRepoPulls"></a>
# **listRepoPulls**
> List&lt;RemotePullRequest&gt; listRepoPulls(id)

List repo pulls

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | 
    try {
      List<RemotePullRequest> result = apiInstance.listRepoPulls(id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#listRepoPulls");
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
| **id** | **UUID**|  | |

### Return type

[**List&lt;RemotePullRequest&gt;**](RemotePullRequest.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listRepos"></a>
# **listRepos**
> List&lt;AutomationRepoPublic&gt; listRepos()

List repos

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    try {
      List<AutomationRepoPublic> result = apiInstance.listRepos();
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#listRepos");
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

[**List&lt;AutomationRepoPublic&gt;**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="reindexRepo"></a>
# **reindexRepo**
> AutomationRepoIndexResult reindexRepo(projectId)

Reindex repo

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      AutomationRepoIndexResult result = apiInstance.reindexRepo(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#reindexRepo");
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

[**AutomationRepoIndexResult**](AutomationRepoIndexResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="reindexRepoById"></a>
# **reindexRepoById**
> AutomationRepoIndexResult reindexRepoById(id)

Reindex repo by id

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | 
    try {
      AutomationRepoIndexResult result = apiInstance.reindexRepoById(id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#reindexRepoById");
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
| **id** | **UUID**|  | |

### Return type

[**AutomationRepoIndexResult**](AutomationRepoIndexResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="setProjectDefaultRepo"></a>
# **setProjectDefaultRepo**
> AutomationRepoPublic setProjectDefaultRepo(projectId, setProjectDefaultRepo)

Set project default repo

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    SetProjectDefaultRepo setProjectDefaultRepo = new SetProjectDefaultRepo(); // SetProjectDefaultRepo | 
    try {
      AutomationRepoPublic result = apiInstance.setProjectDefaultRepo(projectId, setProjectDefaultRepo);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#setProjectDefaultRepo");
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
| **setProjectDefaultRepo** | [**SetProjectDefaultRepo**](SetProjectDefaultRepo.md)|  | |

### Return type

[**AutomationRepoPublic**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="setRepoProjects"></a>
# **setRepoProjects**
> AutomationRepoPublic setRepoProjects(id, setRepoProjects)

Set repo projects

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | 
    SetRepoProjects setRepoProjects = new SetRepoProjects(); // SetRepoProjects | 
    try {
      AutomationRepoPublic result = apiInstance.setRepoProjects(id, setRepoProjects);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#setRepoProjects");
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
| **id** | **UUID**|  | |
| **setRepoProjects** | [**SetRepoProjects**](SetRepoProjects.md)|  | |

### Return type

[**AutomationRepoPublic**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="testRepo"></a>
# **testRepo**
> AutomationRepoTestResult testRepo(projectId)

Test repo

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      AutomationRepoTestResult result = apiInstance.testRepo(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#testRepo");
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

[**AutomationRepoTestResult**](AutomationRepoTestResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="testRepoById"></a>
# **testRepoById**
> AutomationRepoTestResult testRepoById(id)

Test repo by id

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | 
    try {
      AutomationRepoTestResult result = apiInstance.testRepoById(id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#testRepoById");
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
| **id** | **UUID**|  | |

### Return type

[**AutomationRepoTestResult**](AutomationRepoTestResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="testRepoPreview"></a>
# **testRepoPreview**
> AutomationRepoTestResult testRepoPreview(testAutomationRepoBody)

Test repo preview

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    TestAutomationRepoBody testAutomationRepoBody = new TestAutomationRepoBody(); // TestAutomationRepoBody | 
    try {
      AutomationRepoTestResult result = apiInstance.testRepoPreview(testAutomationRepoBody);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#testRepoPreview");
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
| **testAutomationRepoBody** | [**TestAutomationRepoBody**](TestAutomationRepoBody.md)|  | |

### Return type

[**AutomationRepoTestResult**](AutomationRepoTestResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="updateRepo"></a>
# **updateRepo**
> AutomationRepoPublic updateRepo(id, updateAutomationRepo)

Update repo

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | 
    UpdateAutomationRepo updateAutomationRepo = new UpdateAutomationRepo(); // UpdateAutomationRepo | 
    try {
      AutomationRepoPublic result = apiInstance.updateRepo(id, updateAutomationRepo);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#updateRepo");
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
| **id** | **UUID**|  | |
| **updateAutomationRepo** | [**UpdateAutomationRepo**](UpdateAutomationRepo.md)|  | |

### Return type

[**AutomationRepoPublic**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="upsertRepo"></a>
# **upsertRepo**
> AutomationRepoPublic upsertRepo(projectId, upsertAutomationRepo)

Upsert repo

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AutomationRepoApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AutomationRepoApi apiInstance = new AutomationRepoApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UpsertAutomationRepo upsertAutomationRepo = new UpsertAutomationRepo(); // UpsertAutomationRepo | 
    try {
      AutomationRepoPublic result = apiInstance.upsertRepo(projectId, upsertAutomationRepo);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AutomationRepoApi#upsertRepo");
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
| **upsertAutomationRepo** | [**UpsertAutomationRepo**](UpsertAutomationRepo.md)|  | |

### Return type

[**AutomationRepoPublic**](AutomationRepoPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

