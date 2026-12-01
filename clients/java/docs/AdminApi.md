# AdminApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**applyRollback**](AdminApi.md#applyRollback) | **POST** /api/v1/admin/updates/rollback | Apply rollback |
| [**applyUpdate**](AdminApi.md#applyUpdate) | **POST** /api/v1/admin/updates/apply | Apply update |
| [**checkUpdates**](AdminApi.md#checkUpdates) | **POST** /api/v1/admin/updates/check | Check updates |
| [**createIntegrationAdminIntegrations**](AdminApi.md#createIntegrationAdminIntegrations) | **POST** /api/v1/admin/integrations | Create integration |
| [**createInvite**](AdminApi.md#createInvite) | **POST** /api/v1/admin/invites | Create invite |
| [**deleteIntegrationAdminIntegrations**](AdminApi.md#deleteIntegrationAdminIntegrations) | **DELETE** /api/v1/admin/integrations/{id} | Delete integration |
| [**deleteSampleData**](AdminApi.md#deleteSampleData) | **DELETE** /api/v1/admin/sample-data | Delete sample data |
| [**downloadVersionBackup**](AdminApi.md#downloadVersionBackup) | **GET** /api/v1/admin/updates/version-backups/{backup_id}/download | Download version backup |
| [**getJobAdminUpdatesJobs**](AdminApi.md#getJobAdminUpdatesJobs) | **GET** /api/v1/admin/updates/jobs/{job_id} | Get job |
| [**getPrefs**](AdminApi.md#getPrefs) | **GET** /api/v1/admin/updates/preferences | Get prefs |
| [**getSampleData**](AdminApi.md#getSampleData) | **GET** /api/v1/admin/sample-data | Get sample data |
| [**getSettings**](AdminApi.md#getSettings) | **GET** /api/v1/admin/settings | Get settings |
| [**getUpdates**](AdminApi.md#getUpdates) | **GET** /api/v1/admin/updates | Get updates |
| [**listAuditEvents**](AdminApi.md#listAuditEvents) | **GET** /api/v1/admin/audit-events | List audit events |
| [**listIntegrationsAdminIntegrations**](AdminApi.md#listIntegrationsAdminIntegrations) | **GET** /api/v1/admin/integrations | List integrations |
| [**listInvites**](AdminApi.md#listInvites) | **GET** /api/v1/admin/invites | List invites |
| [**listJobs**](AdminApi.md#listJobs) | **GET** /api/v1/admin/updates/jobs | List jobs |
| [**listProviders**](AdminApi.md#listProviders) | **GET** /api/v1/admin/sso/providers | List providers |
| [**listVersionBackups**](AdminApi.md#listVersionBackups) | **GET** /api/v1/admin/updates/version-backups | List version backups |
| [**patchProvider**](AdminApi.md#patchProvider) | **PATCH** /api/v1/admin/sso/providers/{id} | PATCH is retained as a compatibility alias and is documented separately so the OpenAPI contract exactly matches the Axum method table. |
| [**putPrefs**](AdminApi.md#putPrefs) | **PUT** /api/v1/admin/updates/preferences | Put prefs |
| [**putSettings**](AdminApi.md#putSettings) | **PUT** /api/v1/admin/settings | Put settings |
| [**reseedSampleData**](AdminApi.md#reseedSampleData) | **POST** /api/v1/admin/sample-data/reseed | Reseed sample data |
| [**revokeInvite**](AdminApi.md#revokeInvite) | **DELETE** /api/v1/admin/invites/{id} | Revoke invite |
| [**updateProvider**](AdminApi.md#updateProvider) | **PUT** /api/v1/admin/sso/providers/{id} | Update provider |


<a id="applyRollback"></a>
# **applyRollback**
> ApplyUpdateResponse applyRollback(applyRollbackRequest)

Apply rollback

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    ApplyRollbackRequest applyRollbackRequest = new ApplyRollbackRequest(); // ApplyRollbackRequest | 
    try {
      ApplyUpdateResponse result = apiInstance.applyRollback(applyRollbackRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#applyRollback");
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
| **applyRollbackRequest** | [**ApplyRollbackRequest**](ApplyRollbackRequest.md)|  | |

### Return type

[**ApplyUpdateResponse**](ApplyUpdateResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **202** | Response |  -  |

<a id="applyUpdate"></a>
# **applyUpdate**
> ApplyUpdateResponse applyUpdate(applyUpdateRequest)

Apply update

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    ApplyUpdateRequest applyUpdateRequest = new ApplyUpdateRequest(); // ApplyUpdateRequest | 
    try {
      ApplyUpdateResponse result = apiInstance.applyUpdate(applyUpdateRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#applyUpdate");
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
| **applyUpdateRequest** | [**ApplyUpdateRequest**](ApplyUpdateRequest.md)|  | |

### Return type

[**ApplyUpdateResponse**](ApplyUpdateResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **202** | Response |  -  |

<a id="checkUpdates"></a>
# **checkUpdates**
> UpdatesStatus checkUpdates(force)

Check updates

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    Boolean force = true; // Boolean | Bypass auto-check backoff
    try {
      UpdatesStatus result = apiInstance.checkUpdates(force);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#checkUpdates");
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
| **force** | **Boolean**| Bypass auto-check backoff | [optional] |

### Return type

[**UpdatesStatus**](UpdatesStatus.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="createIntegrationAdminIntegrations"></a>
# **createIntegrationAdminIntegrations**
> IntegrationSetting createIntegrationAdminIntegrations(upsertIntegrationSetting)

Create integration

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    UpsertIntegrationSetting upsertIntegrationSetting = new UpsertIntegrationSetting(); // UpsertIntegrationSetting | 
    try {
      IntegrationSetting result = apiInstance.createIntegrationAdminIntegrations(upsertIntegrationSetting);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#createIntegrationAdminIntegrations");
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
| **upsertIntegrationSetting** | [**UpsertIntegrationSetting**](UpsertIntegrationSetting.md)|  | |

### Return type

[**IntegrationSetting**](IntegrationSetting.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created integration setting |  -  |

<a id="createInvite"></a>
# **createInvite**
> CreateInviteResponse createInvite(createInviteRequest)

Create invite

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    CreateInviteRequest createInviteRequest = new CreateInviteRequest(); // CreateInviteRequest | 
    try {
      CreateInviteResponse result = apiInstance.createInvite(createInviteRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#createInvite");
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
| **createInviteRequest** | [**CreateInviteRequest**](CreateInviteRequest.md)|  | |

### Return type

[**CreateInviteResponse**](CreateInviteResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created invite (token shown once) |  -  |
| **403** | Forbidden (RFC 9457 problem+json) |  -  |

<a id="deleteIntegrationAdminIntegrations"></a>
# **deleteIntegrationAdminIntegrations**
> deleteIntegrationAdminIntegrations(id)

Delete integration

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | Integration setting id
    try {
      apiInstance.deleteIntegrationAdminIntegrations(id);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#deleteIntegrationAdminIntegrations");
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
| **id** | **UUID**| Integration setting id | |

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

<a id="deleteSampleData"></a>
# **deleteSampleData**
> SampleDataSummary deleteSampleData()

Delete sample data

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    try {
      SampleDataSummary result = apiInstance.deleteSampleData();
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#deleteSampleData");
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

[**SampleDataSummary**](SampleDataSummary.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Sample data removed |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |
| **403** | Forbidden (RFC 9457 problem+json) |  -  |

<a id="downloadVersionBackup"></a>
# **downloadVersionBackup**
> downloadVersionBackup(backupId)

Download version backup

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    String backupId = "backupId_example"; // String | 
    try {
      apiInstance.downloadVersionBackup(backupId);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#downloadVersionBackup");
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
| **backupId** | **String**|  | |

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
| **200** | gzip tarball of the version backup bundle |  -  |

<a id="getJobAdminUpdatesJobs"></a>
# **getJobAdminUpdatesJobs**
> UpdateJobPublic getJobAdminUpdatesJobs(jobId)

Get job

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    UUID jobId = UUID.randomUUID(); // UUID | 
    try {
      UpdateJobPublic result = apiInstance.getJobAdminUpdatesJobs(jobId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#getJobAdminUpdatesJobs");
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
| **jobId** | **UUID**|  | |

### Return type

[**UpdateJobPublic**](UpdateJobPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="getPrefs"></a>
# **getPrefs**
> UpdatesPreferences getPrefs()

Get prefs

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    try {
      UpdatesPreferences result = apiInstance.getPrefs();
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#getPrefs");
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

[**UpdatesPreferences**](UpdatesPreferences.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="getSampleData"></a>
# **getSampleData**
> SampleDataStatus getSampleData()

Get sample data

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    try {
      SampleDataStatus result = apiInstance.getSampleData();
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#getSampleData");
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

[**SampleDataStatus**](SampleDataStatus.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Sample data status |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |
| **403** | Forbidden (RFC 9457 problem+json) |  -  |

<a id="getSettings"></a>
# **getSettings**
> InstanceSettings getSettings()

Get settings

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    try {
      InstanceSettings result = apiInstance.getSettings();
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#getSettings");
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

[**InstanceSettings**](InstanceSettings.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Instance settings |  -  |

<a id="getUpdates"></a>
# **getUpdates**
> UpdatesStatus getUpdates()

Get updates

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    try {
      UpdatesStatus result = apiInstance.getUpdates();
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#getUpdates");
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

[**UpdatesStatus**](UpdatesStatus.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listAuditEvents"></a>
# **listAuditEvents**
> PageAuditEvent listAuditEvents(action, actorUserId, resourceType, resourceId, since, until, from, to, limit, offset)

List audit events

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    String action = "action_example"; // String | Exact action match (e.g. `instance.rollback`, `user.create`).
    UUID actorUserId = UUID.randomUUID(); // UUID | Filter by acting user id.
    String resourceType = "resourceType_example"; // String | Filter by resource_type (exact).
    String resourceId = "resourceId_example"; // String | Filter by resource_id (exact; typically used with resource_type).
    OffsetDateTime since = OffsetDateTime.now(); // OffsetDateTime | Inclusive lower bound on `created_at` (alias: `from`).
    OffsetDateTime until = OffsetDateTime.now(); // OffsetDateTime | Inclusive upper bound on `created_at` (alias: `to`).
    OffsetDateTime from = OffsetDateTime.now(); // OffsetDateTime | Alias for `since`.
    OffsetDateTime to = OffsetDateTime.now(); // OffsetDateTime | Alias for `until`.
    Long limit = 56L; // Long | Max rows (default 50, max 500).
    Long offset = 56L; // Long | Rows to skip (default 0).
    try {
      PageAuditEvent result = apiInstance.listAuditEvents(action, actorUserId, resourceType, resourceId, since, until, from, to, limit, offset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#listAuditEvents");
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
| **action** | **String**| Exact action match (e.g. &#x60;instance.rollback&#x60;, &#x60;user.create&#x60;). | [optional] |
| **actorUserId** | **UUID**| Filter by acting user id. | [optional] |
| **resourceType** | **String**| Filter by resource_type (exact). | [optional] |
| **resourceId** | **String**| Filter by resource_id (exact; typically used with resource_type). | [optional] |
| **since** | **OffsetDateTime**| Inclusive lower bound on &#x60;created_at&#x60; (alias: &#x60;from&#x60;). | [optional] |
| **until** | **OffsetDateTime**| Inclusive upper bound on &#x60;created_at&#x60; (alias: &#x60;to&#x60;). | [optional] |
| **from** | **OffsetDateTime**| Alias for &#x60;since&#x60;. | [optional] |
| **to** | **OffsetDateTime**| Alias for &#x60;until&#x60;. | [optional] |
| **limit** | **Long**| Max rows (default 50, max 500). | [optional] |
| **offset** | **Long**| Rows to skip (default 0). | [optional] |

### Return type

[**PageAuditEvent**](PageAuditEvent.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Paginated audit events (newest first) |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |
| **403** | Forbidden (RFC 9457 problem+json) |  -  |

<a id="listIntegrationsAdminIntegrations"></a>
# **listIntegrationsAdminIntegrations**
> List&lt;IntegrationSetting&gt; listIntegrationsAdminIntegrations()

List integrations

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    try {
      List<IntegrationSetting> result = apiInstance.listIntegrationsAdminIntegrations();
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#listIntegrationsAdminIntegrations");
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

[**List&lt;IntegrationSetting&gt;**](IntegrationSetting.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Integration settings placeholders |  -  |

<a id="listInvites"></a>
# **listInvites**
> List&lt;InvitePublic&gt; listInvites(status)

List invites

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    String status = "status_example"; // String | pending (default) | accepted | all
    try {
      List<InvitePublic> result = apiInstance.listInvites(status);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#listInvites");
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
| **status** | **String**| pending (default) | accepted | all | [optional] |

### Return type

[**List&lt;InvitePublic&gt;**](InvitePublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Invites |  -  |

<a id="listJobs"></a>
# **listJobs**
> UpdateJobList listJobs()

List jobs

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    try {
      UpdateJobList result = apiInstance.listJobs();
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#listJobs");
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

[**UpdateJobList**](UpdateJobList.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listProviders"></a>
# **listProviders**
> List&lt;SsoProviderAdmin&gt; listProviders()

List providers

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    try {
      List<SsoProviderAdmin> result = apiInstance.listProviders();
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#listProviders");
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

[**List&lt;SsoProviderAdmin&gt;**](SsoProviderAdmin.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | SSO providers |  -  |

<a id="listVersionBackups"></a>
# **listVersionBackups**
> VersionBackupList listVersionBackups()

List version backups

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    try {
      VersionBackupList result = apiInstance.listVersionBackups();
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#listVersionBackups");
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

[**VersionBackupList**](VersionBackupList.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="patchProvider"></a>
# **patchProvider**
> SsoProviderAdmin patchProvider(id, updateSsoProviderRequest)

PATCH is retained as a compatibility alias and is documented separately so the OpenAPI contract exactly matches the Axum method table.

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | Provider id
    UpdateSsoProviderRequest updateSsoProviderRequest = new UpdateSsoProviderRequest(); // UpdateSsoProviderRequest | 
    try {
      SsoProviderAdmin result = apiInstance.patchProvider(id, updateSsoProviderRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#patchProvider");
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
| **id** | **UUID**| Provider id | |
| **updateSsoProviderRequest** | [**UpdateSsoProviderRequest**](UpdateSsoProviderRequest.md)|  | |

### Return type

[**SsoProviderAdmin**](SsoProviderAdmin.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated provider |  -  |

<a id="putPrefs"></a>
# **putPrefs**
> UpdatesPreferences putPrefs(updatePreferencesRequest)

Put prefs

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    UpdatePreferencesRequest updatePreferencesRequest = new UpdatePreferencesRequest(); // UpdatePreferencesRequest | 
    try {
      UpdatesPreferences result = apiInstance.putPrefs(updatePreferencesRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#putPrefs");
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
| **updatePreferencesRequest** | [**UpdatePreferencesRequest**](UpdatePreferencesRequest.md)|  | |

### Return type

[**UpdatesPreferences**](UpdatesPreferences.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="putSettings"></a>
# **putSettings**
> InstanceSettings putSettings(updateInstanceSettings)

Put settings

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    UpdateInstanceSettings updateInstanceSettings = new UpdateInstanceSettings(); // UpdateInstanceSettings | 
    try {
      InstanceSettings result = apiInstance.putSettings(updateInstanceSettings);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#putSettings");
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
| **updateInstanceSettings** | [**UpdateInstanceSettings**](UpdateInstanceSettings.md)|  | |

### Return type

[**InstanceSettings**](InstanceSettings.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated settings |  -  |

<a id="reseedSampleData"></a>
# **reseedSampleData**
> SampleDataStatus reseedSampleData(reseedSampleDataRequest)

Reseed sample data

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    ReseedSampleDataRequest reseedSampleDataRequest = new ReseedSampleDataRequest(); // ReseedSampleDataRequest | 
    try {
      SampleDataStatus result = apiInstance.reseedSampleData(reseedSampleDataRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#reseedSampleData");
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
| **reseedSampleDataRequest** | [**ReseedSampleDataRequest**](ReseedSampleDataRequest.md)|  | |

### Return type

[**SampleDataStatus**](SampleDataStatus.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Sample data seeded |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |
| **403** | Forbidden (RFC 9457 problem+json) |  -  |

<a id="revokeInvite"></a>
# **revokeInvite**
> revokeInvite(id)

Revoke invite

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | Invite id
    try {
      apiInstance.revokeInvite(id);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#revokeInvite");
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
| **id** | **UUID**| Invite id | |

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
| **204** | Revoked |  -  |
| **403** | Forbidden (RFC 9457 problem+json) |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |

<a id="updateProvider"></a>
# **updateProvider**
> SsoProviderAdmin updateProvider(id, updateSsoProviderRequest)

Update provider

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.AdminApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    AdminApi apiInstance = new AdminApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | Provider id
    UpdateSsoProviderRequest updateSsoProviderRequest = new UpdateSsoProviderRequest(); // UpdateSsoProviderRequest | 
    try {
      SsoProviderAdmin result = apiInstance.updateProvider(id, updateSsoProviderRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminApi#updateProvider");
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
| **id** | **UUID**| Provider id | |
| **updateSsoProviderRequest** | [**UpdateSsoProviderRequest**](UpdateSsoProviderRequest.md)|  | |

### Return type

[**SsoProviderAdmin**](SsoProviderAdmin.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated provider |  -  |

