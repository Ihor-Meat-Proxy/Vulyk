# CasesApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**bulkCases**](CasesApi.md#bulkcasesoperation) | **POST** /api/v1/projects/{project_id}/cases/bulk | Bulk cases |
| [**cloneCase**](CasesApi.md#clonecase) | **POST** /api/v1/projects/{project_id}/cases/{case_id}/clone | Clone case |
| [**createCase**](CasesApi.md#createcase) | **POST** /api/v1/projects/{project_id}/cases | Create case |
| [**deleteCase**](CasesApi.md#deletecase) | **DELETE** /api/v1/projects/{project_id}/cases/{case_id} | Delete case |
| [**exportCasePdfByIdOrKey**](CasesApi.md#exportcasepdfbyidorkey) | **GET** /api/v1/cases/{id_or_key}/export.pdf | Export case pdf by id or key |
| [**exportCasePdfProject**](CasesApi.md#exportcasepdfproject) | **GET** /api/v1/projects/{project_id}/cases/{id_or_key}/export.pdf | Export case pdf project |
| [**exportCasesBulkHandler**](CasesApi.md#exportcasesbulkhandler) | **POST** /api/v1/projects/{project_id}/cases/export | Export cases bulk handler |
| [**getCase**](CasesApi.md#getcase) | **GET** /api/v1/projects/{project_id}/cases/{case_id} | Get case |
| [**getCaseByKey**](CasesApi.md#getcasebykey) | **GET** /api/v1/cases/by-key/{key} | Get case by key |
| [**getVersion**](CasesApi.md#getversion) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/versions/{version} | Get version |
| [**listCaseResultsById**](CasesApi.md#listcaseresultsbyid) | **GET** /api/v1/cases/{case_id}/results | List case results by id |
| [**listCaseResultsProject**](CasesApi.md#listcaseresultsproject) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/results | List case results project |
| [**listCases**](CasesApi.md#listcases) | **GET** /api/v1/projects/{project_id}/cases | List cases |
| [**listSimilarCases**](CasesApi.md#listsimilarcases) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/similar | List similar cases |
| [**listVersions**](CasesApi.md#listversions) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/versions | List versions |
| [**searchCases**](CasesApi.md#searchcases) | **GET** /api/v1/projects/{project_id}/cases/search | Search cases |
| [**setCustomFields**](CasesApi.md#setcustomfields) | **POST** /api/v1/projects/{project_id}/cases/{case_id}/custom-fields | Set custom fields |
| [**updateCase**](CasesApi.md#updatecase) | **PUT** /api/v1/projects/{project_id}/cases/{case_id} | Update case |



## bulkCases

> BulkCasesResponse bulkCases(projectId, bulkCasesRequest)

Bulk cases

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { BulkCasesOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // BulkCasesRequest
    bulkCasesRequest: ...,
  } satisfies BulkCasesOperationRequest;

  try {
    const data = await api.bulkCases(body);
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
| **projectId** | `string` |  | [Defaults to `undefined`] |
| **bulkCasesRequest** | [BulkCasesRequest](BulkCasesRequest.md) |  | |

### Return type

[**BulkCasesResponse**](BulkCasesResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Bulk result |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## cloneCase

> TestCaseDetail cloneCase(projectId, caseId, cloneCase)

Clone case

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { CloneCaseRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Source case id
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CloneCase
    cloneCase: ...,
  } satisfies CloneCaseRequest;

  try {
    const data = await api.cloneCase(body);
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
| **caseId** | `string` | Source case id | [Defaults to `undefined`] |
| **cloneCase** | [CloneCase](CloneCase.md) |  | |

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Cloned case |  -  |
| **403** | Forbidden (RFC 9457 problem+json) |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## createCase

> TestCaseDetail createCase(projectId, createCase)

Create case

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { CreateCaseRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateCase
    createCase: ...,
  } satisfies CreateCaseRequest;

  try {
    const data = await api.createCase(body);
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
| **createCase** | [CreateCase](CreateCase.md) |  | |

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created case |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## deleteCase

> deleteCase(projectId, caseId)

Delete case

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { DeleteCaseRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Case id
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteCaseRequest;

  try {
    const data = await api.deleteCase(body);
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
| **caseId** | `string` | Case id | [Defaults to `undefined`] |

### Return type

`void` (Empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **204** | Deleted |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## exportCasePdfByIdOrKey

> exportCasePdfByIdOrKey(idOrKey, results, locale)

Export case pdf by id or key

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { ExportCasePdfByIdOrKeyRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string | Case UUID or key
    idOrKey: idOrKey_example,
    // number | Latest mixed results to include (default 5) (optional)
    results: 789,
    // string | Label locale: en, uk, fr, es, de (optional)
    locale: locale_example,
  } satisfies ExportCasePdfByIdOrKeyRequest;

  try {
    const data = await api.exportCasePdfByIdOrKey(body);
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
| **idOrKey** | `string` | Case UUID or key | [Defaults to `undefined`] |
| **results** | `number` | Latest mixed results to include (default 5) | [Optional] [Defaults to `undefined`] |
| **locale** | `string` | Label locale: en, uk, fr, es, de | [Optional] [Defaults to `undefined`] |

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
| **200** | Case PDF export |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## exportCasePdfProject

> exportCasePdfProject(projectId, idOrKey, results, locale)

Export case pdf project

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { ExportCasePdfProjectRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Case UUID or key (e.g. PLTK-2194)
    idOrKey: idOrKey_example,
    // number | Latest mixed results to include (default 5, max 50) (optional)
    results: 789,
    // string | Label locale: en, uk, fr, es, de (optional)
    locale: locale_example,
  } satisfies ExportCasePdfProjectRequest;

  try {
    const data = await api.exportCasePdfProject(body);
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
| **idOrKey** | `string` | Case UUID or key (e.g. PLTK-2194) | [Defaults to `undefined`] |
| **results** | `number` | Latest mixed results to include (default 5, max 50) | [Optional] [Defaults to `undefined`] |
| **locale** | `string` | Label locale: en, uk, fr, es, de | [Optional] [Defaults to `undefined`] |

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
| **200** | Case PDF export |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## exportCasesBulkHandler

> exportCasesBulkHandler(projectId, bulkExportRequest)

Export cases bulk handler

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { ExportCasesBulkHandlerRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // BulkExportRequest
    bulkExportRequest: ...,
  } satisfies ExportCasesBulkHandlerRequest;

  try {
    const data = await api.exportCasesBulkHandler(body);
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
| **bulkExportRequest** | [BulkExportRequest](BulkExportRequest.md) |  | |

### Return type

`void` (Empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Single PDF or ZIP of PDFs |  -  |
| **400** | Bad request (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getCase

> TestCaseDetail getCase(projectId, caseId)

Get case

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { GetCaseRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Case id
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetCaseRequest;

  try {
    const data = await api.getCase(body);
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
| **caseId** | `string` | Case id | [Defaults to `undefined`] |

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Case detail |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getCaseByKey

> TestCaseDetail getCaseByKey(key)

Get case by key

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { GetCaseByKeyRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string | Human-readable case key (PREFIX-N), case-insensitive
    key: key_example,
  } satisfies GetCaseByKeyRequest;

  try {
    const data = await api.getCaseByKey(body);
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
| **key** | `string` | Human-readable case key (PREFIX-N), case-insensitive | [Defaults to `undefined`] |

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Case detail |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |
| **410** | Gone (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getVersion

> CaseVersion getVersion(projectId, caseId, version)

Get version

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { GetVersionRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // number
    version: 56,
  } satisfies GetVersionRequest;

  try {
    const data = await api.getVersion(body);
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
| **projectId** | `string` |  | [Defaults to `undefined`] |
| **caseId** | `string` |  | [Defaults to `undefined`] |
| **version** | `number` |  | [Defaults to `undefined`] |

### Return type

[**CaseVersion**](CaseVersion.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Version snapshot |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listCaseResultsById

> CaseResultsPage listCaseResultsById(caseId, runId, status, userId, from, to, limit, offset, includeSteps)

List case results by id

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { ListCaseResultsByIdRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string (optional)
    runId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string (optional)
    status: status_example,
    // string (optional)
    userId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string (optional)
    from: from_example,
    // string (optional)
    to: to_example,
    // number (optional)
    limit: 789,
    // number (optional)
    offset: 789,
    // boolean (optional)
    includeSteps: true,
  } satisfies ListCaseResultsByIdRequest;

  try {
    const data = await api.listCaseResultsById(body);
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
| **caseId** | `string` |  | [Defaults to `undefined`] |
| **runId** | `string` |  | [Optional] [Defaults to `undefined`] |
| **status** | `string` |  | [Optional] [Defaults to `undefined`] |
| **userId** | `string` |  | [Optional] [Defaults to `undefined`] |
| **from** | `string` |  | [Optional] [Defaults to `undefined`] |
| **to** | `string` |  | [Optional] [Defaults to `undefined`] |
| **limit** | `number` |  | [Optional] [Defaults to `undefined`] |
| **offset** | `number` |  | [Optional] [Defaults to `undefined`] |
| **includeSteps** | `boolean` |  | [Optional] [Defaults to `undefined`] |

### Return type

[**CaseResultsPage**](CaseResultsPage.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Case result history across runs |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listCaseResultsProject

> CaseResultsPage listCaseResultsProject(projectId, caseId, runId, status, userId, from, to, limit, offset, includeSteps)

List case results project

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { ListCaseResultsProjectRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string (optional)
    runId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string (optional)
    status: status_example,
    // string (optional)
    userId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string (optional)
    from: from_example,
    // string (optional)
    to: to_example,
    // number (optional)
    limit: 789,
    // number (optional)
    offset: 789,
    // boolean (optional)
    includeSteps: true,
  } satisfies ListCaseResultsProjectRequest;

  try {
    const data = await api.listCaseResultsProject(body);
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
| **projectId** | `string` |  | [Defaults to `undefined`] |
| **caseId** | `string` |  | [Defaults to `undefined`] |
| **runId** | `string` |  | [Optional] [Defaults to `undefined`] |
| **status** | `string` |  | [Optional] [Defaults to `undefined`] |
| **userId** | `string` |  | [Optional] [Defaults to `undefined`] |
| **from** | `string` |  | [Optional] [Defaults to `undefined`] |
| **to** | `string` |  | [Optional] [Defaults to `undefined`] |
| **limit** | `number` |  | [Optional] [Defaults to `undefined`] |
| **offset** | `number` |  | [Optional] [Defaults to `undefined`] |
| **includeSteps** | `boolean` |  | [Optional] [Defaults to `undefined`] |

### Return type

[**CaseResultsPage**](CaseResultsPage.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Case result history across runs |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listCases

> PageTestCaseListItem listCases(projectId, suiteId, directOnly, unfiledOnly, q, tag, status, priority, automated, sort, order, cfIds, cf, limit, offset)

List cases

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { ListCasesRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Filter by suite/folder (includes descendants by default) (optional)
    suiteId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // boolean | If true with suite_id, only direct cases in that folder (optional)
    directOnly: true,
    // boolean | If true, only cases with no suite_id (optional)
    unfiledOnly: true,
    // string | Full-text / title search (optional)
    q: q_example,
    // string | Filter by tag name (optional)
    tag: tag_example,
    // string | Filter by status (optional)
    status: status_example,
    // string | Filter by priority (optional)
    priority: priority_example,
    // boolean | Filter by built-in Automated (true = external_key or last_automation_at set) (optional)
    automated: true,
    // string | Sort field (default|key|title|priority|status|automated|last_run_status|updated_at|created_at|folder|tags|sort_order|cf:<uuid>) (optional)
    sort: sort_example,
    // string | asc (default) or desc (optional)
    order: order_example,
    // string | Comma-separated custom field ids to include on each row (optional)
    cfIds: cfIds_example,
    // string | JSON map of custom field_id → value (optional)
    cf: cf_example,
    // number | Page size (default 50, max 500) (optional)
    limit: 789,
    // number | Offset (default 0) (optional)
    offset: 789,
  } satisfies ListCasesRequest;

  try {
    const data = await api.listCases(body);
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
| **suiteId** | `string` | Filter by suite/folder (includes descendants by default) | [Optional] [Defaults to `undefined`] |
| **directOnly** | `boolean` | If true with suite_id, only direct cases in that folder | [Optional] [Defaults to `undefined`] |
| **unfiledOnly** | `boolean` | If true, only cases with no suite_id | [Optional] [Defaults to `undefined`] |
| **q** | `string` | Full-text / title search | [Optional] [Defaults to `undefined`] |
| **tag** | `string` | Filter by tag name | [Optional] [Defaults to `undefined`] |
| **status** | `string` | Filter by status | [Optional] [Defaults to `undefined`] |
| **priority** | `string` | Filter by priority | [Optional] [Defaults to `undefined`] |
| **automated** | `boolean` | Filter by built-in Automated (true &#x3D; external_key or last_automation_at set) | [Optional] [Defaults to `undefined`] |
| **sort** | `string` | Sort field (default|key|title|priority|status|automated|last_run_status|updated_at|created_at|folder|tags|sort_order|cf:&lt;uuid&gt;) | [Optional] [Defaults to `undefined`] |
| **order** | `string` | asc (default) or desc | [Optional] [Defaults to `undefined`] |
| **cfIds** | `string` | Comma-separated custom field ids to include on each row | [Optional] [Defaults to `undefined`] |
| **cf** | `string` | JSON map of custom field_id → value | [Optional] [Defaults to `undefined`] |
| **limit** | `number` | Page size (default 50, max 500) | [Optional] [Defaults to `undefined`] |
| **offset** | `number` | Offset (default 0) | [Optional] [Defaults to `undefined`] |

### Return type

[**PageTestCaseListItem**](PageTestCaseListItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Paginated cases |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listSimilarCases

> SimilarCasesResponse listSimilarCases(projectId, caseId, limit)

List similar cases

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { ListSimilarCasesRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Case id
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // number | Max neighbors (default 10, max 50) (optional)
    limit: 789,
  } satisfies ListSimilarCasesRequest;

  try {
    const data = await api.listSimilarCases(body);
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
| **caseId** | `string` | Case id | [Defaults to `undefined`] |
| **limit** | `number` | Max neighbors (default 10, max 50) | [Optional] [Defaults to `undefined`] |

### Return type

[**SimilarCasesResponse**](SimilarCasesResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Similar cases with field diffs |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listVersions

> Array&lt;CaseVersionSummary&gt; listVersions(projectId, caseId)

List versions

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { ListVersionsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListVersionsRequest;

  try {
    const data = await api.listVersions(body);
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
| **projectId** | `string` |  | [Defaults to `undefined`] |
| **caseId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**Array&lt;CaseVersionSummary&gt;**](CaseVersionSummary.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Version history |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## searchCases

> PageTestCaseListItem searchCases(projectId, q, limit, offset)

Search cases

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { SearchCasesRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Search query (optional)
    q: q_example,
    // number (optional)
    limit: 789,
    // number (optional)
    offset: 789,
  } satisfies SearchCasesRequest;

  try {
    const data = await api.searchCases(body);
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
| **q** | `string` | Search query | [Optional] [Defaults to `undefined`] |
| **limit** | `number` |  | [Optional] [Defaults to `undefined`] |
| **offset** | `number` |  | [Optional] [Defaults to `undefined`] |

### Return type

[**PageTestCaseListItem**](PageTestCaseListItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | FTS search results |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## setCustomFields

> TestCaseDetail setCustomFields(projectId, caseId, setCustomFieldValue)

Set custom fields

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { SetCustomFieldsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // Array<SetCustomFieldValue>
    setCustomFieldValue: ...,
  } satisfies SetCustomFieldsRequest;

  try {
    const data = await api.setCustomFields(body);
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
| **projectId** | `string` |  | [Defaults to `undefined`] |
| **caseId** | `string` |  | [Defaults to `undefined`] |
| **setCustomFieldValue** | `Array<SetCustomFieldValue>` |  | |

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated case |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateCase

> TestCaseDetail updateCase(projectId, caseId, updateCase)

Update case

### Example

```ts
import {
  Configuration,
  CasesApi,
} from '@vulyk/client';
import type { UpdateCaseRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CasesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Case id
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateCase
    updateCase: ...,
  } satisfies UpdateCaseRequest;

  try {
    const data = await api.updateCase(body);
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
| **caseId** | `string` | Case id | [Defaults to `undefined`] |
| **updateCase** | [UpdateCase](UpdateCase.md) |  | |

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated case |  -  |
| **409** | Conflict (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

