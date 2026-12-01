# CiApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createCiConfig**](CiApi.md#createCiConfig) | **POST** /api/v1/projects/{project_id}/ci-configs | Create ci config |
| [**deleteCiConfig**](CiApi.md#deleteCiConfig) | **DELETE** /api/v1/ci-configs/{id} | Delete ci config |
| [**dispatchCi**](CiApi.md#dispatchCi) | **POST** /api/v1/ci-configs/{id}/dispatch | Dispatch ci |
| [**getCiConfig**](CiApi.md#getCiConfig) | **GET** /api/v1/ci-configs/{id} | Get ci config |
| [**getDispatch**](CiApi.md#getDispatch) | **GET** /api/v1/ci-dispatches/{id} | Get dispatch |
| [**listCiConfigs**](CiApi.md#listCiConfigs) | **GET** /api/v1/projects/{project_id}/ci-configs | List ci configs |
| [**listDispatches**](CiApi.md#listDispatches) | **GET** /api/v1/projects/{project_id}/ci-dispatches | List dispatches |
| [**runInCi**](CiApi.md#runInCi) | **POST** /api/v1/projects/{project_id}/run-in-ci | Run in ci |
| [**testCiConfig**](CiApi.md#testCiConfig) | **POST** /api/v1/ci-configs/{id}/test | Test ci config |
| [**updateCiConfig**](CiApi.md#updateCiConfig) | **PUT** /api/v1/ci-configs/{id} | Update ci config |


<a id="createCiConfig"></a>
# **createCiConfig**
> CiConfigPublic createCiConfig(projectId, createCiConfig)

Create ci config

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiApi apiInstance = new CiApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    CreateCiConfig createCiConfig = new CreateCiConfig(); // CreateCiConfig | 
    try {
      CiConfigPublic result = apiInstance.createCiConfig(projectId, createCiConfig);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiApi#createCiConfig");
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
| **createCiConfig** | [**CreateCiConfig**](CreateCiConfig.md)|  | |

### Return type

[**CiConfigPublic**](CiConfigPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created |  -  |

<a id="deleteCiConfig"></a>
# **deleteCiConfig**
> deleteCiConfig(id)

Delete ci config

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiApi apiInstance = new CiApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | CI config id
    try {
      apiInstance.deleteCiConfig(id);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiApi#deleteCiConfig");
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
| **id** | **UUID**| CI config id | |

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

<a id="dispatchCi"></a>
# **dispatchCi**
> CiDispatch dispatchCi(id, dispatchCiRequest)

Dispatch ci

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiApi apiInstance = new CiApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | CI config id
    DispatchCiRequest dispatchCiRequest = new DispatchCiRequest(); // DispatchCiRequest | 
    try {
      CiDispatch result = apiInstance.dispatchCi(id, dispatchCiRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiApi#dispatchCi");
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
| **id** | **UUID**| CI config id | |
| **dispatchCiRequest** | [**DispatchCiRequest**](DispatchCiRequest.md)|  | |

### Return type

[**CiDispatch**](CiDispatch.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Dispatch record |  -  |

<a id="getCiConfig"></a>
# **getCiConfig**
> CiConfigPublic getCiConfig(id)

Get ci config

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiApi apiInstance = new CiApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | CI config id
    try {
      CiConfigPublic result = apiInstance.getCiConfig(id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiApi#getCiConfig");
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
| **id** | **UUID**| CI config id | |

### Return type

[**CiConfigPublic**](CiConfigPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | CI config |  -  |

<a id="getDispatch"></a>
# **getDispatch**
> CiDispatch getDispatch(id)

Get dispatch

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiApi apiInstance = new CiApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | Dispatch id
    try {
      CiDispatch result = apiInstance.getDispatch(id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiApi#getDispatch");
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
| **id** | **UUID**| Dispatch id | |

### Return type

[**CiDispatch**](CiDispatch.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Dispatch |  -  |

<a id="listCiConfigs"></a>
# **listCiConfigs**
> List&lt;CiConfigPublic&gt; listCiConfigs(projectId)

List ci configs

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiApi apiInstance = new CiApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      List<CiConfigPublic> result = apiInstance.listCiConfigs(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiApi#listCiConfigs");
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

[**List&lt;CiConfigPublic&gt;**](CiConfigPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | CI configs |  -  |

<a id="listDispatches"></a>
# **listDispatches**
> List&lt;CiDispatch&gt; listDispatches(projectId)

List dispatches

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiApi apiInstance = new CiApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      List<CiDispatch> result = apiInstance.listDispatches(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiApi#listDispatches");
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

[**List&lt;CiDispatch&gt;**](CiDispatch.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Dispatches |  -  |

<a id="runInCi"></a>
# **runInCi**
> RunInCiResponse runInCi(projectId, runInCiRequest)

Run in ci

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiApi apiInstance = new CiApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    RunInCiRequest runInCiRequest = new RunInCiRequest(); // RunInCiRequest | 
    try {
      RunInCiResponse result = apiInstance.runInCi(projectId, runInCiRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiApi#runInCi");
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
| **runInCiRequest** | [**RunInCiRequest**](RunInCiRequest.md)|  | |

### Return type

[**RunInCiResponse**](RunInCiResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="testCiConfig"></a>
# **testCiConfig**
> CiConfigTestResult testCiConfig(id)

Test ci config

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiApi apiInstance = new CiApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | CI config id
    try {
      CiConfigTestResult result = apiInstance.testCiConfig(id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiApi#testCiConfig");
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
| **id** | **UUID**| CI config id | |

### Return type

[**CiConfigTestResult**](CiConfigTestResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Connection probe |  -  |

<a id="updateCiConfig"></a>
# **updateCiConfig**
> CiConfigPublic updateCiConfig(id, updateCiConfig)

Update ci config

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CiApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CiApi apiInstance = new CiApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | CI config id
    UpdateCiConfig updateCiConfig = new UpdateCiConfig(); // UpdateCiConfig | 
    try {
      CiConfigPublic result = apiInstance.updateCiConfig(id, updateCiConfig);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CiApi#updateCiConfig");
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
| **id** | **UUID**| CI config id | |
| **updateCiConfig** | [**UpdateCiConfig**](UpdateCiConfig.md)|  | |

### Return type

[**CiConfigPublic**](CiConfigPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated |  -  |

