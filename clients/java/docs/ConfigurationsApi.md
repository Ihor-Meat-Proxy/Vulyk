# ConfigurationsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createConfiguration**](ConfigurationsApi.md#createConfiguration) | **POST** /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations | Create configuration |
| [**createConfigurationGroup**](ConfigurationsApi.md#createConfigurationGroup) | **POST** /api/v1/projects/{project_id}/configuration-groups | Create configuration group |
| [**deleteConfiguration**](ConfigurationsApi.md#deleteConfiguration) | **DELETE** /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id} | Delete configuration |
| [**deleteConfigurationGroup**](ConfigurationsApi.md#deleteConfigurationGroup) | **DELETE** /api/v1/projects/{project_id}/configuration-groups/{group_id} | Delete configuration group |
| [**getConfiguration**](ConfigurationsApi.md#getConfiguration) | **GET** /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id} | Get configuration |
| [**getConfigurationGroup**](ConfigurationsApi.md#getConfigurationGroup) | **GET** /api/v1/projects/{project_id}/configuration-groups/{group_id} | Get configuration group |
| [**listConfigurationGroups**](ConfigurationsApi.md#listConfigurationGroups) | **GET** /api/v1/projects/{project_id}/configuration-groups | List configuration groups |
| [**listConfigurations**](ConfigurationsApi.md#listConfigurations) | **GET** /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations | List configurations |
| [**listRunConfigurations**](ConfigurationsApi.md#listRunConfigurations) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/configurations | List run configurations |
| [**updateConfiguration**](ConfigurationsApi.md#updateConfiguration) | **PUT** /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id} | Update configuration |
| [**updateConfigurationGroup**](ConfigurationsApi.md#updateConfigurationGroup) | **PUT** /api/v1/projects/{project_id}/configuration-groups/{group_id} | Update configuration group |


<a id="createConfiguration"></a>
# **createConfiguration**
> ConfigurationDetail createConfiguration(projectId, groupId, createConfiguration)

Create configuration

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ConfigurationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ConfigurationsApi apiInstance = new ConfigurationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID groupId = UUID.randomUUID(); // UUID | 
    CreateConfiguration createConfiguration = new CreateConfiguration(); // CreateConfiguration | 
    try {
      ConfigurationDetail result = apiInstance.createConfiguration(projectId, groupId, createConfiguration);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ConfigurationsApi#createConfiguration");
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
| **groupId** | **UUID**|  | |
| **createConfiguration** | [**CreateConfiguration**](CreateConfiguration.md)|  | |

### Return type

[**ConfigurationDetail**](ConfigurationDetail.md)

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

<a id="createConfigurationGroup"></a>
# **createConfigurationGroup**
> ConfigurationGroupDetail createConfigurationGroup(projectId, createConfigurationGroup)

Create configuration group

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ConfigurationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ConfigurationsApi apiInstance = new ConfigurationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    CreateConfigurationGroup createConfigurationGroup = new CreateConfigurationGroup(); // CreateConfigurationGroup | 
    try {
      ConfigurationGroupDetail result = apiInstance.createConfigurationGroup(projectId, createConfigurationGroup);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ConfigurationsApi#createConfigurationGroup");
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
| **createConfigurationGroup** | [**CreateConfigurationGroup**](CreateConfigurationGroup.md)|  | |

### Return type

[**ConfigurationGroupDetail**](ConfigurationGroupDetail.md)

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

<a id="deleteConfiguration"></a>
# **deleteConfiguration**
> deleteConfiguration(projectId, groupId, configurationId)

Delete configuration

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ConfigurationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ConfigurationsApi apiInstance = new ConfigurationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID groupId = UUID.randomUUID(); // UUID | 
    UUID configurationId = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.deleteConfiguration(projectId, groupId, configurationId);
    } catch (ApiException e) {
      System.err.println("Exception when calling ConfigurationsApi#deleteConfiguration");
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
| **groupId** | **UUID**|  | |
| **configurationId** | **UUID**|  | |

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

<a id="deleteConfigurationGroup"></a>
# **deleteConfigurationGroup**
> deleteConfigurationGroup(projectId, groupId)

Delete configuration group

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ConfigurationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ConfigurationsApi apiInstance = new ConfigurationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID groupId = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.deleteConfigurationGroup(projectId, groupId);
    } catch (ApiException e) {
      System.err.println("Exception when calling ConfigurationsApi#deleteConfigurationGroup");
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
| **groupId** | **UUID**|  | |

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

<a id="getConfiguration"></a>
# **getConfiguration**
> ConfigurationDetail getConfiguration(projectId, groupId, configurationId)

Get configuration

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ConfigurationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ConfigurationsApi apiInstance = new ConfigurationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID groupId = UUID.randomUUID(); // UUID | 
    UUID configurationId = UUID.randomUUID(); // UUID | 
    try {
      ConfigurationDetail result = apiInstance.getConfiguration(projectId, groupId, configurationId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ConfigurationsApi#getConfiguration");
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
| **groupId** | **UUID**|  | |
| **configurationId** | **UUID**|  | |

### Return type

[**ConfigurationDetail**](ConfigurationDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Configuration with variables |  -  |

<a id="getConfigurationGroup"></a>
# **getConfigurationGroup**
> ConfigurationGroupDetail getConfigurationGroup(projectId, groupId)

Get configuration group

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ConfigurationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ConfigurationsApi apiInstance = new ConfigurationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID groupId = UUID.randomUUID(); // UUID | 
    try {
      ConfigurationGroupDetail result = apiInstance.getConfigurationGroup(projectId, groupId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ConfigurationsApi#getConfigurationGroup");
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
| **groupId** | **UUID**|  | |

### Return type

[**ConfigurationGroupDetail**](ConfigurationGroupDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Group with configurations |  -  |

<a id="listConfigurationGroups"></a>
# **listConfigurationGroups**
> List&lt;ConfigurationGroupSummary&gt; listConfigurationGroups(projectId)

List configuration groups

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ConfigurationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ConfigurationsApi apiInstance = new ConfigurationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    try {
      List<ConfigurationGroupSummary> result = apiInstance.listConfigurationGroups(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ConfigurationsApi#listConfigurationGroups");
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

[**List&lt;ConfigurationGroupSummary&gt;**](ConfigurationGroupSummary.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Configuration groups |  -  |

<a id="listConfigurations"></a>
# **listConfigurations**
> List&lt;ConfigurationDetail&gt; listConfigurations(projectId, groupId)

List configurations

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ConfigurationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ConfigurationsApi apiInstance = new ConfigurationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID groupId = UUID.randomUUID(); // UUID | 
    try {
      List<ConfigurationDetail> result = apiInstance.listConfigurations(projectId, groupId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ConfigurationsApi#listConfigurations");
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
| **groupId** | **UUID**|  | |

### Return type

[**List&lt;ConfigurationDetail&gt;**](ConfigurationDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Configurations in group |  -  |

<a id="listRunConfigurations"></a>
# **listRunConfigurations**
> List&lt;RunConfigurationView&gt; listRunConfigurations(projectId, runId)

List run configurations

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ConfigurationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ConfigurationsApi apiInstance = new ConfigurationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String runId = "runId_example"; // String | Run UUID, display_id, or slug
    try {
      List<RunConfigurationView> result = apiInstance.listRunConfigurations(projectId, runId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ConfigurationsApi#listRunConfigurations");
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

[**List&lt;RunConfigurationView&gt;**](RunConfigurationView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Run matrix cells for report filters |  -  |

<a id="updateConfiguration"></a>
# **updateConfiguration**
> ConfigurationDetail updateConfiguration(projectId, groupId, configurationId, updateConfiguration)

Update configuration

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ConfigurationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ConfigurationsApi apiInstance = new ConfigurationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID groupId = UUID.randomUUID(); // UUID | 
    UUID configurationId = UUID.randomUUID(); // UUID | 
    UpdateConfiguration updateConfiguration = new UpdateConfiguration(); // UpdateConfiguration | 
    try {
      ConfigurationDetail result = apiInstance.updateConfiguration(projectId, groupId, configurationId, updateConfiguration);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ConfigurationsApi#updateConfiguration");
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
| **groupId** | **UUID**|  | |
| **configurationId** | **UUID**|  | |
| **updateConfiguration** | [**UpdateConfiguration**](UpdateConfiguration.md)|  | |

### Return type

[**ConfigurationDetail**](ConfigurationDetail.md)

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

<a id="updateConfigurationGroup"></a>
# **updateConfigurationGroup**
> ConfigurationGroupDetail updateConfigurationGroup(projectId, groupId, updateConfigurationGroup)

Update configuration group

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ConfigurationsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ConfigurationsApi apiInstance = new ConfigurationsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID groupId = UUID.randomUUID(); // UUID | 
    UpdateConfigurationGroup updateConfigurationGroup = new UpdateConfigurationGroup(); // UpdateConfigurationGroup | 
    try {
      ConfigurationGroupDetail result = apiInstance.updateConfigurationGroup(projectId, groupId, updateConfigurationGroup);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ConfigurationsApi#updateConfigurationGroup");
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
| **groupId** | **UUID**|  | |
| **updateConfigurationGroup** | [**UpdateConfigurationGroup**](UpdateConfigurationGroup.md)|  | |

### Return type

[**ConfigurationGroupDetail**](ConfigurationGroupDetail.md)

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

