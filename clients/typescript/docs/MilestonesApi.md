# MilestonesApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createMilestone**](MilestonesApi.md#createmilestone) | **POST** /api/v1/projects/{project_id}/milestones | Create milestone |
| [**deleteMilestone**](MilestonesApi.md#deletemilestone) | **DELETE** /api/v1/projects/{project_id}/milestones/{milestone_id} | Delete milestone |
| [**getMilestone**](MilestonesApi.md#getmilestone) | **GET** /api/v1/projects/{project_id}/milestones/{milestone_id} | Get milestone |
| [**getMilestoneReport**](MilestonesApi.md#getmilestonereport) | **GET** /api/v1/projects/{project_id}/milestones/{milestone_id}/report | Get milestone report |
| [**listMilestones**](MilestonesApi.md#listmilestones) | **GET** /api/v1/projects/{project_id}/milestones | List milestones |
| [**updateMilestone**](MilestonesApi.md#updatemilestone) | **PUT** /api/v1/projects/{project_id}/milestones/{milestone_id} | Update milestone |



## createMilestone

> Milestone createMilestone(projectId, createMilestone)

Create milestone

### Example

```ts
import {
  Configuration,
  MilestonesApi,
} from '@vulyk/client';
import type { CreateMilestoneRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new MilestonesApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateMilestone
    createMilestone: ...,
  } satisfies CreateMilestoneRequest;

  try {
    const data = await api.createMilestone(body);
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
| **createMilestone** | [CreateMilestone](CreateMilestone.md) |  | |

### Return type

[**Milestone**](Milestone.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## deleteMilestone

> deleteMilestone(projectId, milestoneId)

Delete milestone

### Example

```ts
import {
  Configuration,
  MilestonesApi,
} from '@vulyk/client';
import type { DeleteMilestoneRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new MilestonesApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    milestoneId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteMilestoneRequest;

  try {
    const data = await api.deleteMilestone(body);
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
| **milestoneId** | `string` |  | [Defaults to `undefined`] |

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


## getMilestone

> Milestone getMilestone(projectId, milestoneId)

Get milestone

### Example

```ts
import {
  Configuration,
  MilestonesApi,
} from '@vulyk/client';
import type { GetMilestoneRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new MilestonesApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    milestoneId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetMilestoneRequest;

  try {
    const data = await api.getMilestone(body);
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
| **milestoneId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**Milestone**](Milestone.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Milestone |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getMilestoneReport

> MilestoneReport getMilestoneReport(projectId, milestoneId)

Get milestone report

### Example

```ts
import {
  Configuration,
  MilestonesApi,
} from '@vulyk/client';
import type { GetMilestoneReportRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new MilestonesApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    milestoneId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetMilestoneReportRequest;

  try {
    const data = await api.getMilestoneReport(body);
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
| **milestoneId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**MilestoneReport**](MilestoneReport.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Milestone report |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listMilestones

> Array&lt;Milestone&gt; listMilestones(projectId)

List milestones

### Example

```ts
import {
  Configuration,
  MilestonesApi,
} from '@vulyk/client';
import type { ListMilestonesRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new MilestonesApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListMilestonesRequest;

  try {
    const data = await api.listMilestones(body);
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

### Return type

[**Array&lt;Milestone&gt;**](Milestone.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Milestones |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateMilestone

> Milestone updateMilestone(projectId, milestoneId, updateMilestone)

Update milestone

### Example

```ts
import {
  Configuration,
  MilestonesApi,
} from '@vulyk/client';
import type { UpdateMilestoneRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new MilestonesApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    milestoneId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateMilestone
    updateMilestone: ...,
  } satisfies UpdateMilestoneRequest;

  try {
    const data = await api.updateMilestone(body);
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
| **milestoneId** | `string` |  | [Defaults to `undefined`] |
| **updateMilestone** | [UpdateMilestone](UpdateMilestone.md) |  | |

### Return type

[**Milestone**](Milestone.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

