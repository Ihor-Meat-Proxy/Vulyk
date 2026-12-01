# CasesApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**bulkCases**](CasesApi.md#bulkCases) | **POST** /api/v1/projects/{project_id}/cases/bulk | Bulk cases |
| [**cloneCase**](CasesApi.md#cloneCase) | **POST** /api/v1/projects/{project_id}/cases/{case_id}/clone | Clone case |
| [**createCase**](CasesApi.md#createCase) | **POST** /api/v1/projects/{project_id}/cases | Create case |
| [**deleteCase**](CasesApi.md#deleteCase) | **DELETE** /api/v1/projects/{project_id}/cases/{case_id} | Delete case |
| [**exportCasePdfByIdOrKey**](CasesApi.md#exportCasePdfByIdOrKey) | **GET** /api/v1/cases/{id_or_key}/export.pdf | Export case pdf by id or key |
| [**exportCasePdfProject**](CasesApi.md#exportCasePdfProject) | **GET** /api/v1/projects/{project_id}/cases/{id_or_key}/export.pdf | Export case pdf project |
| [**exportCasesBulkHandler**](CasesApi.md#exportCasesBulkHandler) | **POST** /api/v1/projects/{project_id}/cases/export | Export cases bulk handler |
| [**getCase**](CasesApi.md#getCase) | **GET** /api/v1/projects/{project_id}/cases/{case_id} | Get case |
| [**getCaseByKey**](CasesApi.md#getCaseByKey) | **GET** /api/v1/cases/by-key/{key} | Get case by key |
| [**getVersion**](CasesApi.md#getVersion) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/versions/{version} | Get version |
| [**listCaseResultsById**](CasesApi.md#listCaseResultsById) | **GET** /api/v1/cases/{case_id}/results | List case results by id |
| [**listCaseResultsProject**](CasesApi.md#listCaseResultsProject) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/results | List case results project |
| [**listCases**](CasesApi.md#listCases) | **GET** /api/v1/projects/{project_id}/cases | List cases |
| [**listSimilarCases**](CasesApi.md#listSimilarCases) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/similar | List similar cases |
| [**listVersions**](CasesApi.md#listVersions) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/versions | List versions |
| [**searchCases**](CasesApi.md#searchCases) | **GET** /api/v1/projects/{project_id}/cases/search | Search cases |
| [**setCustomFields**](CasesApi.md#setCustomFields) | **POST** /api/v1/projects/{project_id}/cases/{case_id}/custom-fields | Set custom fields |
| [**updateCase**](CasesApi.md#updateCase) | **PUT** /api/v1/projects/{project_id}/cases/{case_id} | Update case |


<a id="bulkCases"></a>
# **bulkCases**
> BulkCasesResponse bulkCases(projectId, bulkCasesRequest)

Bulk cases

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    BulkCasesRequest bulkCasesRequest = new BulkCasesRequest(); // BulkCasesRequest | 
    try {
      BulkCasesResponse result = apiInstance.bulkCases(projectId, bulkCasesRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#bulkCases");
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
| **bulkCasesRequest** | [**BulkCasesRequest**](BulkCasesRequest.md)|  | |

### Return type

[**BulkCasesResponse**](BulkCasesResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Bulk result |  -  |

<a id="cloneCase"></a>
# **cloneCase**
> TestCaseDetail cloneCase(projectId, caseId, cloneCase)

Clone case

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID caseId = UUID.randomUUID(); // UUID | Source case id
    CloneCase cloneCase = new CloneCase(); // CloneCase | 
    try {
      TestCaseDetail result = apiInstance.cloneCase(projectId, caseId, cloneCase);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#cloneCase");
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
| **caseId** | **UUID**| Source case id | |
| **cloneCase** | [**CloneCase**](CloneCase.md)|  | |

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Cloned case |  -  |
| **403** | Forbidden (RFC 9457 problem+json) |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |

<a id="createCase"></a>
# **createCase**
> TestCaseDetail createCase(projectId, createCase)

Create case

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    CreateCase createCase = new CreateCase(); // CreateCase | 
    try {
      TestCaseDetail result = apiInstance.createCase(projectId, createCase);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#createCase");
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
| **createCase** | [**CreateCase**](CreateCase.md)|  | |

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created case |  -  |

<a id="deleteCase"></a>
# **deleteCase**
> deleteCase(projectId, caseId)

Delete case

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID caseId = UUID.randomUUID(); // UUID | Case id
    try {
      apiInstance.deleteCase(projectId, caseId);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#deleteCase");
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

<a id="exportCasePdfByIdOrKey"></a>
# **exportCasePdfByIdOrKey**
> exportCasePdfByIdOrKey(idOrKey, results, locale)

Export case pdf by id or key

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    String idOrKey = "idOrKey_example"; // String | Case UUID or key
    Long results = 56L; // Long | Latest mixed results to include (default 5)
    String locale = "locale_example"; // String | Label locale: en, uk, fr, es, de
    try {
      apiInstance.exportCasePdfByIdOrKey(idOrKey, results, locale);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#exportCasePdfByIdOrKey");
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
| **idOrKey** | **String**| Case UUID or key | |
| **results** | **Long**| Latest mixed results to include (default 5) | [optional] |
| **locale** | **String**| Label locale: en, uk, fr, es, de | [optional] |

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
| **200** | Case PDF export |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |

<a id="exportCasePdfProject"></a>
# **exportCasePdfProject**
> exportCasePdfProject(projectId, idOrKey, results, locale)

Export case pdf project

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    String idOrKey = "idOrKey_example"; // String | Case UUID or key (e.g. PLTK-2194)
    Long results = 56L; // Long | Latest mixed results to include (default 5, max 50)
    String locale = "locale_example"; // String | Label locale: en, uk, fr, es, de
    try {
      apiInstance.exportCasePdfProject(projectId, idOrKey, results, locale);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#exportCasePdfProject");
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
| **idOrKey** | **String**| Case UUID or key (e.g. PLTK-2194) | |
| **results** | **Long**| Latest mixed results to include (default 5, max 50) | [optional] |
| **locale** | **String**| Label locale: en, uk, fr, es, de | [optional] |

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
| **200** | Case PDF export |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |

<a id="exportCasesBulkHandler"></a>
# **exportCasesBulkHandler**
> exportCasesBulkHandler(projectId, bulkExportRequest)

Export cases bulk handler

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    BulkExportRequest bulkExportRequest = new BulkExportRequest(); // BulkExportRequest | 
    try {
      apiInstance.exportCasesBulkHandler(projectId, bulkExportRequest);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#exportCasesBulkHandler");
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
| **bulkExportRequest** | [**BulkExportRequest**](BulkExportRequest.md)|  | |

### Return type

null (empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Single PDF or ZIP of PDFs |  -  |
| **400** | Bad request (RFC 9457 problem+json) |  -  |

<a id="getCase"></a>
# **getCase**
> TestCaseDetail getCase(projectId, caseId)

Get case

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID caseId = UUID.randomUUID(); // UUID | Case id
    try {
      TestCaseDetail result = apiInstance.getCase(projectId, caseId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#getCase");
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

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Case detail |  -  |

<a id="getCaseByKey"></a>
# **getCaseByKey**
> TestCaseDetail getCaseByKey(key)

Get case by key

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    String key = "key_example"; // String | Human-readable case key (PREFIX-N), case-insensitive
    try {
      TestCaseDetail result = apiInstance.getCaseByKey(key);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#getCaseByKey");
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
| **key** | **String**| Human-readable case key (PREFIX-N), case-insensitive | |

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Case detail |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |
| **410** | Gone (RFC 9457 problem+json) |  -  |

<a id="getVersion"></a>
# **getVersion**
> CaseVersion getVersion(projectId, caseId, version)

Get version

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID caseId = UUID.randomUUID(); // UUID | 
    Integer version = 56; // Integer | 
    try {
      CaseVersion result = apiInstance.getVersion(projectId, caseId, version);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#getVersion");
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
| **version** | **Integer**|  | |

### Return type

[**CaseVersion**](CaseVersion.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Version snapshot |  -  |

<a id="listCaseResultsById"></a>
# **listCaseResultsById**
> CaseResultsPage listCaseResultsById(caseId, runId, status, userId, from, to, limit, offset, includeSteps)

List case results by id

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    UUID caseId = UUID.randomUUID(); // UUID | 
    UUID runId = UUID.randomUUID(); // UUID | 
    String status = "status_example"; // String | 
    UUID userId = UUID.randomUUID(); // UUID | 
    String from = "from_example"; // String | 
    String to = "to_example"; // String | 
    Long limit = 56L; // Long | 
    Long offset = 56L; // Long | 
    Boolean includeSteps = true; // Boolean | 
    try {
      CaseResultsPage result = apiInstance.listCaseResultsById(caseId, runId, status, userId, from, to, limit, offset, includeSteps);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#listCaseResultsById");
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
| **caseId** | **UUID**|  | |
| **runId** | **UUID**|  | [optional] |
| **status** | **String**|  | [optional] |
| **userId** | **UUID**|  | [optional] |
| **from** | **String**|  | [optional] |
| **to** | **String**|  | [optional] |
| **limit** | **Long**|  | [optional] |
| **offset** | **Long**|  | [optional] |
| **includeSteps** | **Boolean**|  | [optional] |

### Return type

[**CaseResultsPage**](CaseResultsPage.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Case result history across runs |  -  |

<a id="listCaseResultsProject"></a>
# **listCaseResultsProject**
> CaseResultsPage listCaseResultsProject(projectId, caseId, runId, status, userId, from, to, limit, offset, includeSteps)

List case results project

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID caseId = UUID.randomUUID(); // UUID | 
    UUID runId = UUID.randomUUID(); // UUID | 
    String status = "status_example"; // String | 
    UUID userId = UUID.randomUUID(); // UUID | 
    String from = "from_example"; // String | 
    String to = "to_example"; // String | 
    Long limit = 56L; // Long | 
    Long offset = 56L; // Long | 
    Boolean includeSteps = true; // Boolean | 
    try {
      CaseResultsPage result = apiInstance.listCaseResultsProject(projectId, caseId, runId, status, userId, from, to, limit, offset, includeSteps);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#listCaseResultsProject");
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
| **runId** | **UUID**|  | [optional] |
| **status** | **String**|  | [optional] |
| **userId** | **UUID**|  | [optional] |
| **from** | **String**|  | [optional] |
| **to** | **String**|  | [optional] |
| **limit** | **Long**|  | [optional] |
| **offset** | **Long**|  | [optional] |
| **includeSteps** | **Boolean**|  | [optional] |

### Return type

[**CaseResultsPage**](CaseResultsPage.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Case result history across runs |  -  |

<a id="listCases"></a>
# **listCases**
> PageTestCaseListItem listCases(projectId, suiteId, directOnly, unfiledOnly, q, tag, status, priority, automated, sort, order, cfIds, cf, limit, offset)

List cases

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID suiteId = UUID.randomUUID(); // UUID | Filter by suite/folder (includes descendants by default)
    Boolean directOnly = true; // Boolean | If true with suite_id, only direct cases in that folder
    Boolean unfiledOnly = true; // Boolean | If true, only cases with no suite_id
    String q = "q_example"; // String | Full-text / title search
    String tag = "tag_example"; // String | Filter by tag name
    String status = "status_example"; // String | Filter by status
    String priority = "priority_example"; // String | Filter by priority
    Boolean automated = true; // Boolean | Filter by built-in Automated (true = external_key or last_automation_at set)
    String sort = "sort_example"; // String | Sort field (default|key|title|priority|status|automated|last_run_status|updated_at|created_at|folder|tags|sort_order|cf:<uuid>)
    String order = "order_example"; // String | asc (default) or desc
    String cfIds = "cfIds_example"; // String | Comma-separated custom field ids to include on each row
    String cf = "cf_example"; // String | JSON map of custom field_id → value
    Long limit = 56L; // Long | Page size (default 50, max 500)
    Long offset = 56L; // Long | Offset (default 0)
    try {
      PageTestCaseListItem result = apiInstance.listCases(projectId, suiteId, directOnly, unfiledOnly, q, tag, status, priority, automated, sort, order, cfIds, cf, limit, offset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#listCases");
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
| **suiteId** | **UUID**| Filter by suite/folder (includes descendants by default) | [optional] |
| **directOnly** | **Boolean**| If true with suite_id, only direct cases in that folder | [optional] |
| **unfiledOnly** | **Boolean**| If true, only cases with no suite_id | [optional] |
| **q** | **String**| Full-text / title search | [optional] |
| **tag** | **String**| Filter by tag name | [optional] |
| **status** | **String**| Filter by status | [optional] |
| **priority** | **String**| Filter by priority | [optional] |
| **automated** | **Boolean**| Filter by built-in Automated (true &#x3D; external_key or last_automation_at set) | [optional] |
| **sort** | **String**| Sort field (default|key|title|priority|status|automated|last_run_status|updated_at|created_at|folder|tags|sort_order|cf:&lt;uuid&gt;) | [optional] |
| **order** | **String**| asc (default) or desc | [optional] |
| **cfIds** | **String**| Comma-separated custom field ids to include on each row | [optional] |
| **cf** | **String**| JSON map of custom field_id → value | [optional] |
| **limit** | **Long**| Page size (default 50, max 500) | [optional] |
| **offset** | **Long**| Offset (default 0) | [optional] |

### Return type

[**PageTestCaseListItem**](PageTestCaseListItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Paginated cases |  -  |

<a id="listSimilarCases"></a>
# **listSimilarCases**
> SimilarCasesResponse listSimilarCases(projectId, caseId, limit)

List similar cases

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID caseId = UUID.randomUUID(); // UUID | Case id
    Long limit = 56L; // Long | Max neighbors (default 10, max 50)
    try {
      SimilarCasesResponse result = apiInstance.listSimilarCases(projectId, caseId, limit);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#listSimilarCases");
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
| **limit** | **Long**| Max neighbors (default 10, max 50) | [optional] |

### Return type

[**SimilarCasesResponse**](SimilarCasesResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Similar cases with field diffs |  -  |

<a id="listVersions"></a>
# **listVersions**
> List&lt;CaseVersionSummary&gt; listVersions(projectId, caseId)

List versions

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID caseId = UUID.randomUUID(); // UUID | 
    try {
      List<CaseVersionSummary> result = apiInstance.listVersions(projectId, caseId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#listVersions");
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

[**List&lt;CaseVersionSummary&gt;**](CaseVersionSummary.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Version history |  -  |

<a id="searchCases"></a>
# **searchCases**
> PageTestCaseListItem searchCases(projectId, q, limit, offset)

Search cases

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    String q = "q_example"; // String | Search query
    Long limit = 56L; // Long | 
    Long offset = 56L; // Long | 
    try {
      PageTestCaseListItem result = apiInstance.searchCases(projectId, q, limit, offset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#searchCases");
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
| **q** | **String**| Search query | [optional] |
| **limit** | **Long**|  | [optional] |
| **offset** | **Long**|  | [optional] |

### Return type

[**PageTestCaseListItem**](PageTestCaseListItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | FTS search results |  -  |

<a id="setCustomFields"></a>
# **setCustomFields**
> TestCaseDetail setCustomFields(projectId, caseId, setCustomFieldValue)

Set custom fields

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID caseId = UUID.randomUUID(); // UUID | 
    List<SetCustomFieldValue> setCustomFieldValue = Arrays.asList(); // List<SetCustomFieldValue> | 
    try {
      TestCaseDetail result = apiInstance.setCustomFields(projectId, caseId, setCustomFieldValue);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#setCustomFields");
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
| **setCustomFieldValue** | [**List&lt;SetCustomFieldValue&gt;**](SetCustomFieldValue.md)|  | |

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated case |  -  |

<a id="updateCase"></a>
# **updateCase**
> TestCaseDetail updateCase(projectId, caseId, updateCase)

Update case

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CasesApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CasesApi apiInstance = new CasesApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID caseId = UUID.randomUUID(); // UUID | Case id
    UpdateCase updateCase = new UpdateCase(); // UpdateCase | 
    try {
      TestCaseDetail result = apiInstance.updateCase(projectId, caseId, updateCase);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CasesApi#updateCase");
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
| **updateCase** | [**UpdateCase**](UpdateCase.md)|  | |

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated case |  -  |
| **409** | Conflict (RFC 9457 problem+json) |  -  |

