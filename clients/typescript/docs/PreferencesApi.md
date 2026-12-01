# PreferencesApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**deleteCaseListColumns**](PreferencesApi.md#deletecaselistcolumns) | **DELETE** /api/v1/projects/{project_id}/preferences/case-list-columns | Delete case list columns |
| [**getCaseListColumns**](PreferencesApi.md#getcaselistcolumns) | **GET** /api/v1/projects/{project_id}/preferences/case-list-columns | Get case list columns |
| [**putCaseListColumns**](PreferencesApi.md#putcaselistcolumns) | **PUT** /api/v1/projects/{project_id}/preferences/case-list-columns | Put case list columns |



## deleteCaseListColumns

> CaseListColumnsConfig deleteCaseListColumns(projectId)

Delete case list columns

### Example

```ts
import {
  Configuration,
  PreferencesApi,
} from '@vulyk/client';
import type { DeleteCaseListColumnsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new PreferencesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteCaseListColumnsRequest;

  try {
    const data = await api.deleteCaseListColumns(body);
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

[**CaseListColumnsConfig**](CaseListColumnsConfig.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Reset to default |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getCaseListColumns

> CaseListColumnsConfig getCaseListColumns(projectId)

Get case list columns

### Example

```ts
import {
  Configuration,
  PreferencesApi,
} from '@vulyk/client';
import type { GetCaseListColumnsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new PreferencesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetCaseListColumnsRequest;

  try {
    const data = await api.getCaseListColumns(body);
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

[**CaseListColumnsConfig**](CaseListColumnsConfig.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Case list column preferences (defaults when unset) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## putCaseListColumns

> CaseListColumnsConfig putCaseListColumns(projectId, caseListColumnsConfig)

Put case list columns

### Example

```ts
import {
  Configuration,
  PreferencesApi,
} from '@vulyk/client';
import type { PutCaseListColumnsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new PreferencesApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CaseListColumnsConfig
    caseListColumnsConfig: ...,
  } satisfies PutCaseListColumnsRequest;

  try {
    const data = await api.putCaseListColumns(body);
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
| **caseListColumnsConfig** | [CaseListColumnsConfig](CaseListColumnsConfig.md) |  | |

### Return type

[**CaseListColumnsConfig**](CaseListColumnsConfig.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Saved preferences |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

