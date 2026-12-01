# ReportsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**coverage**](ReportsApi.md#coverage) | **GET** /api/v1/projects/{project_id}/reports/coverage | Coverage |
| [**coverageDetail**](ReportsApi.md#coverageDetail) | **GET** /api/v1/projects/{project_id}/reports/coverage/detail | Coverage detail |
| [**exportReport**](ReportsApi.md#exportReport) | **GET** /api/v1/projects/{project_id}/reports/export | Export report |
| [**flaky**](ReportsApi.md#flaky) | **GET** /api/v1/projects/{project_id}/reports/flaky | Flaky |
| [**projectDashboard**](ReportsApi.md#projectDashboard) | **GET** /api/v1/projects/{project_id}/reports/dashboard | Project dashboard |
| [**runCaseExpand**](ReportsApi.md#runCaseExpand) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id}/cases/{case_id} | Run case expand |
| [**runCaseResults**](ReportsApi.md#runCaseResults) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id}/results | Run case results |
| [**runGroups**](ReportsApi.md#runGroups) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id}/groups | Run groups |
| [**runReportDetail**](ReportsApi.md#runReportDetail) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id} | Run report detail |
| [**runSummary**](ReportsApi.md#runSummary) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id}/summary | Run summary |
| [**trends**](ReportsApi.md#trends) | **GET** /api/v1/projects/{project_id}/reports/trends | Trends |


<a id="coverage"></a>
# **coverage**
> RequirementCoverageReport coverage(projectId)

Coverage

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ReportsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ReportsApi apiInstance = new ReportsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      RequirementCoverageReport result = apiInstance.coverage(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ReportsApi#coverage");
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

[**RequirementCoverageReport**](RequirementCoverageReport.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Requirement coverage |  -  |

<a id="coverageDetail"></a>
# **coverageDetail**
> RequirementCoverageDetail coverageDetail(projectId)

Coverage detail

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ReportsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ReportsApi apiInstance = new ReportsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      RequirementCoverageDetail result = apiInstance.coverageDetail(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ReportsApi#coverageDetail");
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

[**RequirementCoverageDetail**](RequirementCoverageDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Coverage drill-down with linked cases |  -  |

<a id="exportReport"></a>
# **exportReport**
> exportReport(projectId, format, report, runId)

Export report

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ReportsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ReportsApi apiInstance = new ReportsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    String format = "format_example"; // String | csv or pdf
    String report = "report_example"; // String | dashboard|coverage|trends|flaky|run|run_results
    UUID runId = UUID.randomUUID(); // UUID | Required when report=run or run_results
    try {
      apiInstance.exportReport(projectId, format, report, runId);
    } catch (ApiException e) {
      System.err.println("Exception when calling ReportsApi#exportReport");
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
| **format** | **String**| csv or pdf | [optional] |
| **report** | **String**| dashboard|coverage|trends|flaky|run|run_results | [optional] |
| **runId** | **UUID**| Required when report&#x3D;run or run_results | [optional] |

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
| **200** | Exported report file |  -  |
| **400** | Bad request (RFC 9457 problem+json) |  -  |

<a id="flaky"></a>
# **flaky**
> FlakyReport flaky(projectId, lookbackRuns, limit)

Flaky

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ReportsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ReportsApi apiInstance = new ReportsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    Long lookbackRuns = 56L; // Long | Recent runs to inspect
    Long limit = 56L; // Long | Max flaky cases
    try {
      FlakyReport result = apiInstance.flaky(projectId, lookbackRuns, limit);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ReportsApi#flaky");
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
| **lookbackRuns** | **Long**| Recent runs to inspect | [optional] |
| **limit** | **Long**| Max flaky cases | [optional] |

### Return type

[**FlakyReport**](FlakyReport.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Flaky cases |  -  |

<a id="projectDashboard"></a>
# **projectDashboard**
> ProjectDashboard projectDashboard(projectId)

Project dashboard

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ReportsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ReportsApi apiInstance = new ReportsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      ProjectDashboard result = apiInstance.projectDashboard(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ReportsApi#projectDashboard");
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

[**ProjectDashboard**](ProjectDashboard.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Per-project dashboard |  -  |

<a id="runCaseExpand"></a>
# **runCaseExpand**
> RunCaseResultExpand runCaseExpand(projectId, runId, caseId)

Run case expand

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ReportsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ReportsApi apiInstance = new ReportsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID runId = UUID.randomUUID(); // UUID | Run id
    UUID caseId = UUID.randomUUID(); // UUID | Case id
    try {
      RunCaseResultExpand result = apiInstance.runCaseExpand(projectId, runId, caseId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ReportsApi#runCaseExpand");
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
| **runId** | **UUID**| Run id | |
| **caseId** | **UUID**| Case id | |

### Return type

[**RunCaseResultExpand**](RunCaseResultExpand.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Expanded steps and comment history |  -  |

<a id="runCaseResults"></a>
# **runCaseResults**
> RunCaseResultsPage runCaseResults(projectId, runId, status, folder, suiteId, priority, assignee, q, sort, limit, offset)

Run case results

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ReportsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ReportsApi apiInstance = new ReportsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID runId = UUID.randomUUID(); // UUID | Run id
    String status = "status_example"; // String | 
    String folder = "folder_example"; // String | Folder path prefix (e.g. `Auth / Login`) or exact match.
    UUID suiteId = UUID.randomUUID(); // UUID | 
    String priority = "priority_example"; // String | 
    String assignee = "assignee_example"; // String | 
    String q = "q_example"; // String | 
    String sort = "sort_example"; // String | `key`, `title`, `status`, `duration`, `folder`, `priority`, `assignee` with optional `_asc` / `_desc` suffix (default `key_asc`).
    Long limit = 56L; // Long | 
    Long offset = 56L; // Long | 
    try {
      RunCaseResultsPage result = apiInstance.runCaseResults(projectId, runId, status, folder, suiteId, priority, assignee, q, sort, limit, offset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ReportsApi#runCaseResults");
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
| **runId** | **UUID**| Run id | |
| **status** | **String**|  | [optional] |
| **folder** | **String**| Folder path prefix (e.g. &#x60;Auth / Login&#x60;) or exact match. | [optional] |
| **suiteId** | **UUID**|  | [optional] |
| **priority** | **String**|  | [optional] |
| **assignee** | **String**|  | [optional] |
| **q** | **String**|  | [optional] |
| **sort** | **String**| &#x60;key&#x60;, &#x60;title&#x60;, &#x60;status&#x60;, &#x60;duration&#x60;, &#x60;folder&#x60;, &#x60;priority&#x60;, &#x60;assignee&#x60; with optional &#x60;_asc&#x60; / &#x60;_desc&#x60; suffix (default &#x60;key_asc&#x60;). | [optional] |
| **limit** | **Long**|  | [optional] |
| **offset** | **Long**|  | [optional] |

### Return type

[**RunCaseResultsPage**](RunCaseResultsPage.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Paginated run case results |  -  |

<a id="runGroups"></a>
# **runGroups**
> RunResultGroups runGroups(projectId, runId, groupBy, status, folder, suiteId, priority, assignee, q)

Run groups

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ReportsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ReportsApi apiInstance = new ReportsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID runId = UUID.randomUUID(); // UUID | Run id
    String groupBy = "groupBy_example"; // String | `folder` (default) or `status`
    String status = "status_example"; // String | 
    String folder = "folder_example"; // String | 
    UUID suiteId = UUID.randomUUID(); // UUID | 
    String priority = "priority_example"; // String | 
    String assignee = "assignee_example"; // String | 
    String q = "q_example"; // String | 
    try {
      RunResultGroups result = apiInstance.runGroups(projectId, runId, groupBy, status, folder, suiteId, priority, assignee, q);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ReportsApi#runGroups");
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
| **runId** | **UUID**| Run id | |
| **groupBy** | **String**| &#x60;folder&#x60; (default) or &#x60;status&#x60; | [optional] |
| **status** | **String**|  | [optional] |
| **folder** | **String**|  | [optional] |
| **suiteId** | **UUID**|  | [optional] |
| **priority** | **String**|  | [optional] |
| **assignee** | **String**|  | [optional] |
| **q** | **String**|  | [optional] |

### Return type

[**RunResultGroups**](RunResultGroups.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Grouped run results |  -  |

<a id="runReportDetail"></a>
# **runReportDetail**
> RunReportDetail runReportDetail(projectId, runId)

Run report detail

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ReportsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ReportsApi apiInstance = new ReportsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID runId = UUID.randomUUID(); // UUID | Run id
    try {
      RunReportDetail result = apiInstance.runReportDetail(projectId, runId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ReportsApi#runReportDetail");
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
| **runId** | **UUID**| Run id | |

### Return type

[**RunReportDetail**](RunReportDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Run report detail |  -  |

<a id="runSummary"></a>
# **runSummary**
> RunSummaryReport runSummary(projectId, runId)

Run summary

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ReportsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ReportsApi apiInstance = new ReportsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID runId = UUID.randomUUID(); // UUID | Run id
    try {
      RunSummaryReport result = apiInstance.runSummary(projectId, runId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ReportsApi#runSummary");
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
| **runId** | **UUID**| Run id | |

### Return type

[**RunSummaryReport**](RunSummaryReport.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Run summary |  -  |

<a id="trends"></a>
# **trends**
> PassFailTrends trends(projectId, granularity, limit)

Trends

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.ReportsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    ReportsApi apiInstance = new ReportsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    String granularity = "granularity_example"; // String | run or day
    Long limit = 56L; // Long | Max points
    try {
      PassFailTrends result = apiInstance.trends(projectId, granularity, limit);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling ReportsApi#trends");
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
| **granularity** | **String**| run or day | [optional] |
| **limit** | **Long**| Max points | [optional] |

### Return type

[**PassFailTrends**](PassFailTrends.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Pass/fail trends |  -  |

