# ReportsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**coverage**](ReportsApi.md#coverage) | **GET** /api/v1/projects/{project_id}/reports/coverage | Coverage |
| [**coverageDetail**](ReportsApi.md#coveragedetail) | **GET** /api/v1/projects/{project_id}/reports/coverage/detail | Coverage detail |
| [**exportReport**](ReportsApi.md#exportreport) | **GET** /api/v1/projects/{project_id}/reports/export | Export report |
| [**flaky**](ReportsApi.md#flaky) | **GET** /api/v1/projects/{project_id}/reports/flaky | Flaky |
| [**projectDashboard**](ReportsApi.md#projectdashboard) | **GET** /api/v1/projects/{project_id}/reports/dashboard | Project dashboard |
| [**runCaseExpand**](ReportsApi.md#runcaseexpand) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id}/cases/{case_id} | Run case expand |
| [**runCaseResults**](ReportsApi.md#runcaseresults) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id}/results | Run case results |
| [**runGroups**](ReportsApi.md#rungroups) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id}/groups | Run groups |
| [**runReportDetail**](ReportsApi.md#runreportdetail) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id} | Run report detail |
| [**runSummary**](ReportsApi.md#runsummary) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id}/summary | Run summary |
| [**trends**](ReportsApi.md#trends) | **GET** /api/v1/projects/{project_id}/reports/trends | Trends |



## coverage

> RequirementCoverageReport coverage(projectId)

Coverage

### Example

```ts
import {
  Configuration,
  ReportsApi,
} from '@vulyk/client';
import type { CoverageRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ReportsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies CoverageRequest;

  try {
    const data = await api.coverage(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` | Project id | [Defaults to `undefined`] |

### Return type

[**RequirementCoverageReport**](RequirementCoverageReport.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Requirement coverage |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## coverageDetail

> RequirementCoverageDetail coverageDetail(projectId)

Coverage detail

### Example

```ts
import {
  Configuration,
  ReportsApi,
} from '@vulyk/client';
import type { CoverageDetailRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ReportsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies CoverageDetailRequest;

  try {
    const data = await api.coverageDetail(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` | Project id | [Defaults to `undefined`] |

### Return type

[**RequirementCoverageDetail**](RequirementCoverageDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Coverage drill-down with linked cases |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## exportReport

> exportReport(projectId, format, report, runId)

Export report

### Example

```ts
import {
  Configuration,
  ReportsApi,
} from '@vulyk/client';
import type { ExportReportRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ReportsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | csv or pdf (optional)
    format: format_example,
    // string | dashboard|coverage|trends|flaky|run|run_results (optional)
    report: report_example,
    // string | Required when report=run or run_results (optional)
    runId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ExportReportRequest;

  try {
    const data = await api.exportReport(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` | Project id | [Defaults to `undefined`] |
| **format** | `string` | csv or pdf | [Optional] [Defaults to `undefined`] |
| **report** | `string` | dashboard|coverage|trends|flaky|run|run_results | [Optional] [Defaults to `undefined`] |
| **runId** | `string` | Required when report&#x3D;run or run_results | [Optional] [Defaults to `undefined`] |

### Return type

`void` (Empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Exported report file |  -  |
| **400** | Bad request (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## flaky

> FlakyReport flaky(projectId, lookbackRuns, limit)

Flaky

### Example

```ts
import {
  Configuration,
  ReportsApi,
} from '@vulyk/client';
import type { FlakyRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ReportsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // number | Recent runs to inspect (optional)
    lookbackRuns: 789,
    // number | Max flaky cases (optional)
    limit: 789,
  } satisfies FlakyRequest;

  try {
    const data = await api.flaky(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` | Project id | [Defaults to `undefined`] |
| **lookbackRuns** | `number` | Recent runs to inspect | [Optional] [Defaults to `undefined`] |
| **limit** | `number` | Max flaky cases | [Optional] [Defaults to `undefined`] |

### Return type

[**FlakyReport**](FlakyReport.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Flaky cases |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## projectDashboard

> ProjectDashboard projectDashboard(projectId)

Project dashboard

### Example

```ts
import {
  Configuration,
  ReportsApi,
} from '@vulyk/client';
import type { ProjectDashboardRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ReportsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ProjectDashboardRequest;

  try {
    const data = await api.projectDashboard(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` | Project id | [Defaults to `undefined`] |

### Return type

[**ProjectDashboard**](ProjectDashboard.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Per-project dashboard |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## runCaseExpand

> RunCaseResultExpand runCaseExpand(projectId, runId, caseId)

Run case expand

### Example

```ts
import {
  Configuration,
  ReportsApi,
} from '@vulyk/client';
import type { RunCaseExpandRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ReportsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run id
    runId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Case id
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies RunCaseExpandRequest;

  try {
    const data = await api.runCaseExpand(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` | Project id | [Defaults to `undefined`] |
| **runId** | `string` | Run id | [Defaults to `undefined`] |
| **caseId** | `string` | Case id | [Defaults to `undefined`] |

### Return type

[**RunCaseResultExpand**](RunCaseResultExpand.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Expanded steps and comment history |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## runCaseResults

> RunCaseResultsPage runCaseResults(projectId, runId, status, folder, suiteId, priority, assignee, q, sort, limit, offset)

Run case results

### Example

```ts
import {
  Configuration,
  ReportsApi,
} from '@vulyk/client';
import type { RunCaseResultsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ReportsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run id
    runId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string (optional)
    status: status_example,
    // string | Folder path prefix (e.g. `Auth / Login`) or exact match. (optional)
    folder: folder_example,
    // string (optional)
    suiteId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string (optional)
    priority: priority_example,
    // string (optional)
    assignee: assignee_example,
    // string (optional)
    q: q_example,
    // string | `key`, `title`, `status`, `duration`, `folder`, `priority`, `assignee` with optional `_asc` / `_desc` suffix (default `key_asc`). (optional)
    sort: sort_example,
    // number (optional)
    limit: 789,
    // number (optional)
    offset: 789,
  } satisfies RunCaseResultsRequest;

  try {
    const data = await api.runCaseResults(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` | Project id | [Defaults to `undefined`] |
| **runId** | `string` | Run id | [Defaults to `undefined`] |
| **status** | `string` |  | [Optional] [Defaults to `undefined`] |
| **folder** | `string` | Folder path prefix (e.g. &#x60;Auth / Login&#x60;) or exact match. | [Optional] [Defaults to `undefined`] |
| **suiteId** | `string` |  | [Optional] [Defaults to `undefined`] |
| **priority** | `string` |  | [Optional] [Defaults to `undefined`] |
| **assignee** | `string` |  | [Optional] [Defaults to `undefined`] |
| **q** | `string` |  | [Optional] [Defaults to `undefined`] |
| **sort** | `string` | &#x60;key&#x60;, &#x60;title&#x60;, &#x60;status&#x60;, &#x60;duration&#x60;, &#x60;folder&#x60;, &#x60;priority&#x60;, &#x60;assignee&#x60; with optional &#x60;_asc&#x60; / &#x60;_desc&#x60; suffix (default &#x60;key_asc&#x60;). | [Optional] [Defaults to `undefined`] |
| **limit** | `number` |  | [Optional] [Defaults to `undefined`] |
| **offset** | `number` |  | [Optional] [Defaults to `undefined`] |

### Return type

[**RunCaseResultsPage**](RunCaseResultsPage.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Paginated run case results |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## runGroups

> RunResultGroups runGroups(projectId, runId, groupBy, status, folder, suiteId, priority, assignee, q)

Run groups

### Example

```ts
import {
  Configuration,
  ReportsApi,
} from '@vulyk/client';
import type { RunGroupsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ReportsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run id
    runId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | `folder` (default) or `status` (optional)
    groupBy: groupBy_example,
    // string (optional)
    status: status_example,
    // string (optional)
    folder: folder_example,
    // string (optional)
    suiteId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string (optional)
    priority: priority_example,
    // string (optional)
    assignee: assignee_example,
    // string (optional)
    q: q_example,
  } satisfies RunGroupsRequest;

  try {
    const data = await api.runGroups(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` | Project id | [Defaults to `undefined`] |
| **runId** | `string` | Run id | [Defaults to `undefined`] |
| **groupBy** | `string` | &#x60;folder&#x60; (default) or &#x60;status&#x60; | [Optional] [Defaults to `undefined`] |
| **status** | `string` |  | [Optional] [Defaults to `undefined`] |
| **folder** | `string` |  | [Optional] [Defaults to `undefined`] |
| **suiteId** | `string` |  | [Optional] [Defaults to `undefined`] |
| **priority** | `string` |  | [Optional] [Defaults to `undefined`] |
| **assignee** | `string` |  | [Optional] [Defaults to `undefined`] |
| **q** | `string` |  | [Optional] [Defaults to `undefined`] |

### Return type

[**RunResultGroups**](RunResultGroups.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Grouped run results |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## runReportDetail

> RunReportDetail runReportDetail(projectId, runId)

Run report detail

### Example

```ts
import {
  Configuration,
  ReportsApi,
} from '@vulyk/client';
import type { RunReportDetailRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ReportsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run id
    runId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies RunReportDetailRequest;

  try {
    const data = await api.runReportDetail(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` | Project id | [Defaults to `undefined`] |
| **runId** | `string` | Run id | [Defaults to `undefined`] |

### Return type

[**RunReportDetail**](RunReportDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Run report detail |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## runSummary

> RunSummaryReport runSummary(projectId, runId)

Run summary

### Example

```ts
import {
  Configuration,
  ReportsApi,
} from '@vulyk/client';
import type { RunSummaryRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ReportsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Run id
    runId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies RunSummaryRequest;

  try {
    const data = await api.runSummary(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` | Project id | [Defaults to `undefined`] |
| **runId** | `string` | Run id | [Defaults to `undefined`] |

### Return type

[**RunSummaryReport**](RunSummaryReport.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Run summary |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## trends

> PassFailTrends trends(projectId, granularity, limit)

Trends

### Example

```ts
import {
  Configuration,
  ReportsApi,
} from '@vulyk/client';
import type { TrendsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ReportsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | run or day (optional)
    granularity: granularity_example,
    // number | Max points (optional)
    limit: 789,
  } satisfies TrendsRequest;

  try {
    const data = await api.trends(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | `string` | Project id | [Defaults to `undefined`] |
| **granularity** | `string` | run or day | [Optional] [Defaults to `undefined`] |
| **limit** | `number` | Max points | [Optional] [Defaults to `undefined`] |

### Return type

[**PassFailTrends**](PassFailTrends.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Pass/fail trends |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

