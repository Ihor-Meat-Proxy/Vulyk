# BackupsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createDestination**](BackupsApi.md#createdestination) | **POST** /api/v1/admin/backups/destinations | Create destination |
| [**createPolicy**](BackupsApi.md#createpolicy) | **POST** /api/v1/admin/backups/policies | Create policy |
| [**deleteDestination**](BackupsApi.md#deletedestination) | **DELETE** /api/v1/admin/backups/destinations/{id} | Delete destination |
| [**deletePolicy**](BackupsApi.md#deletepolicy) | **DELETE** /api/v1/admin/backups/policies/{id} | Delete policy |
| [**downloadRun**](BackupsApi.md#downloadrun) | **GET** /api/v1/admin/backups/runs/{id}/download | Download run |
| [**getDestination**](BackupsApi.md#getdestination) | **GET** /api/v1/admin/backups/destinations/{id} | Get destination |
| [**getRunAdminBackupsRuns**](BackupsApi.md#getrunadminbackupsruns) | **GET** /api/v1/admin/backups/runs/{id} | Get run |
| [**listDestinations**](BackupsApi.md#listdestinations) | **GET** /api/v1/admin/backups/destinations | List destinations |
| [**listPolicies**](BackupsApi.md#listpolicies) | **GET** /api/v1/admin/backups/policies | List policies |
| [**listRunsAdminBackupsRuns**](BackupsApi.md#listrunsadminbackupsruns) | **GET** /api/v1/admin/backups/runs | List runs |
| [**restore**](BackupsApi.md#restoreoperation) | **POST** /api/v1/admin/backups/restore | Restore |
| [**restoreUpload**](BackupsApi.md#restoreupload) | **POST** /api/v1/admin/backups/restore/upload | Restore upload |
| [**runManual**](BackupsApi.md#runmanual) | **POST** /api/v1/admin/backups/run | Run manual |
| [**testDestination**](BackupsApi.md#testdestination) | **POST** /api/v1/admin/backups/destinations/{id}/test | Test destination |
| [**updateDestination**](BackupsApi.md#updatedestination) | **PATCH** /api/v1/admin/backups/destinations/{id} | Update destination |
| [**updatePolicy**](BackupsApi.md#updatepolicy) | **PATCH** /api/v1/admin/backups/policies/{id} | Update policy |



## createDestination

> BackupDestination createDestination(createBackupDestination)

Create destination

### Example

```ts
import {
  Configuration,
  BackupsApi,
} from '@vulyk/client';
import type { CreateDestinationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new BackupsApi(config);

  const body = {
    // CreateBackupDestination
    createBackupDestination: ...,
  } satisfies CreateDestinationRequest;

  try {
    const data = await api.createDestination(body);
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
| **createBackupDestination** | [CreateBackupDestination](CreateBackupDestination.md) |  | |

### Return type

[**BackupDestination**](BackupDestination.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## createPolicy

> BackupPolicy createPolicy(createBackupPolicy)

Create policy

### Example

```ts
import {
  Configuration,
  BackupsApi,
} from '@vulyk/client';
import type { CreatePolicyRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new BackupsApi(config);

  const body = {
    // CreateBackupPolicy
    createBackupPolicy: ...,
  } satisfies CreatePolicyRequest;

  try {
    const data = await api.createPolicy(body);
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
| **createBackupPolicy** | [CreateBackupPolicy](CreateBackupPolicy.md) |  | |

### Return type

[**BackupPolicy**](BackupPolicy.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## deleteDestination

> deleteDestination(id)

Delete destination

### Example

```ts
import {
  Configuration,
  BackupsApi,
} from '@vulyk/client';
import type { DeleteDestinationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new BackupsApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteDestinationRequest;

  try {
    const data = await api.deleteDestination(body);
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
| **id** | `string` |  | [Defaults to `undefined`] |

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


## deletePolicy

> deletePolicy(id)

Delete policy

### Example

```ts
import {
  Configuration,
  BackupsApi,
} from '@vulyk/client';
import type { DeletePolicyRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new BackupsApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeletePolicyRequest;

  try {
    const data = await api.deletePolicy(body);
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
| **id** | `string` |  | [Defaults to `undefined`] |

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


## downloadRun

> downloadRun(id)

Download run

### Example

```ts
import {
  Configuration,
  BackupsApi,
} from '@vulyk/client';
import type { DownloadRunRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new BackupsApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DownloadRunRequest;

  try {
    const data = await api.downloadRun(body);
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
| **id** | `string` |  | [Defaults to `undefined`] |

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
| **200** | ZIP archive |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getDestination

> BackupDestination getDestination(id)

Get destination

### Example

```ts
import {
  Configuration,
  BackupsApi,
} from '@vulyk/client';
import type { GetDestinationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new BackupsApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetDestinationRequest;

  try {
    const data = await api.getDestination(body);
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
| **id** | `string` |  | [Defaults to `undefined`] |

### Return type

[**BackupDestination**](BackupDestination.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getRunAdminBackupsRuns

> BackupRun getRunAdminBackupsRuns(id)

Get run

### Example

```ts
import {
  Configuration,
  BackupsApi,
} from '@vulyk/client';
import type { GetRunAdminBackupsRunsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new BackupsApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetRunAdminBackupsRunsRequest;

  try {
    const data = await api.getRunAdminBackupsRuns(body);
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
| **id** | `string` |  | [Defaults to `undefined`] |

### Return type

[**BackupRun**](BackupRun.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listDestinations

> Array&lt;BackupDestination&gt; listDestinations()

List destinations

### Example

```ts
import {
  Configuration,
  BackupsApi,
} from '@vulyk/client';
import type { ListDestinationsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new BackupsApi(config);

  try {
    const data = await api.listDestinations();
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**Array&lt;BackupDestination&gt;**](BackupDestination.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listPolicies

> Array&lt;BackupPolicy&gt; listPolicies()

List policies

### Example

```ts
import {
  Configuration,
  BackupsApi,
} from '@vulyk/client';
import type { ListPoliciesRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new BackupsApi(config);

  try {
    const data = await api.listPolicies();
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**Array&lt;BackupPolicy&gt;**](BackupPolicy.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listRunsAdminBackupsRuns

> Array&lt;BackupRun&gt; listRunsAdminBackupsRuns(projectId, limit)

List runs

### Example

```ts
import {
  Configuration,
  BackupsApi,
} from '@vulyk/client';
import type { ListRunsAdminBackupsRunsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new BackupsApi(config);

  const body = {
    // string (optional)
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // number (optional)
    limit: 789,
  } satisfies ListRunsAdminBackupsRunsRequest;

  try {
    const data = await api.listRunsAdminBackupsRuns(body);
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
| **projectId** | `string` |  | [Optional] [Defaults to `undefined`] |
| **limit** | `number` |  | [Optional] [Defaults to `undefined`] |

### Return type

[**Array&lt;BackupRun&gt;**](BackupRun.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## restore

> RestorePreview restore(restoreRequest)

Restore

### Example

```ts
import {
  Configuration,
  BackupsApi,
} from '@vulyk/client';
import type { RestoreOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new BackupsApi(config);

  const body = {
    // RestoreRequest
    restoreRequest: ...,
  } satisfies RestoreOperationRequest;

  try {
    const data = await api.restore(body);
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
| **restoreRequest** | [RestoreRequest](RestoreRequest.md) |  | |

### Return type

[**RestorePreview**](RestorePreview.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## restoreUpload

> RestorePreview restoreUpload(requestBody, mode, conflict, targetProjectId, newProjectKey, dryRun)

Restore upload

### Example

```ts
import {
  Configuration,
  BackupsApi,
} from '@vulyk/client';
import type { RestoreUploadRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new BackupsApi(config);

  const body = {
    // Array<number> | ZIP or JSON content archive bytes
    requestBody: ...,
    // string | Restore mode (default: merge) (optional)
    mode: mode_example,
    // string | Conflict strategy (default: skip) (optional)
    conflict: conflict_example,
    // string | Existing project to restore into (optional)
    targetProjectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Key when creating a new project (optional)
    newProjectKey: newProjectKey_example,
    // boolean | Preview only when true (optional)
    dryRun: true,
  } satisfies RestoreUploadRequest;

  try {
    const data = await api.restoreUpload(body);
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
| **requestBody** | `Array<number>` | ZIP or JSON content archive bytes | |
| **mode** | `string` | Restore mode (default: merge) | [Optional] [Defaults to `undefined`] |
| **conflict** | `string` | Conflict strategy (default: skip) | [Optional] [Defaults to `undefined`] |
| **targetProjectId** | `string` | Existing project to restore into | [Optional] [Defaults to `undefined`] |
| **newProjectKey** | `string` | Key when creating a new project | [Optional] [Defaults to `undefined`] |
| **dryRun** | `boolean` | Preview only when true | [Optional] [Defaults to `undefined`] |

### Return type

[**RestorePreview**](RestorePreview.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/octet-stream`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## runManual

> BackupRun runManual(manualBackupRequest)

Run manual

### Example

```ts
import {
  Configuration,
  BackupsApi,
} from '@vulyk/client';
import type { RunManualRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new BackupsApi(config);

  const body = {
    // ManualBackupRequest
    manualBackupRequest: ...,
  } satisfies RunManualRequest;

  try {
    const data = await api.runManual(body);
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
| **manualBackupRequest** | [ManualBackupRequest](ManualBackupRequest.md) |  | |

### Return type

[**BackupRun**](BackupRun.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## testDestination

> BackupTestResult testDestination(id)

Test destination

### Example

```ts
import {
  Configuration,
  BackupsApi,
} from '@vulyk/client';
import type { TestDestinationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new BackupsApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies TestDestinationRequest;

  try {
    const data = await api.testDestination(body);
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
| **id** | `string` |  | [Defaults to `undefined`] |

### Return type

[**BackupTestResult**](BackupTestResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateDestination

> BackupDestination updateDestination(id, updateBackupDestination)

Update destination

### Example

```ts
import {
  Configuration,
  BackupsApi,
} from '@vulyk/client';
import type { UpdateDestinationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new BackupsApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateBackupDestination
    updateBackupDestination: ...,
  } satisfies UpdateDestinationRequest;

  try {
    const data = await api.updateDestination(body);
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
| **id** | `string` |  | [Defaults to `undefined`] |
| **updateBackupDestination** | [UpdateBackupDestination](UpdateBackupDestination.md) |  | |

### Return type

[**BackupDestination**](BackupDestination.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updatePolicy

> BackupPolicy updatePolicy(id, updateBackupPolicy)

Update policy

### Example

```ts
import {
  Configuration,
  BackupsApi,
} from '@vulyk/client';
import type { UpdatePolicyRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new BackupsApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateBackupPolicy
    updateBackupPolicy: ...,
  } satisfies UpdatePolicyRequest;

  try {
    const data = await api.updatePolicy(body);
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
| **id** | `string` |  | [Defaults to `undefined`] |
| **updateBackupPolicy** | [UpdateBackupPolicy](UpdateBackupPolicy.md) |  | |

### Return type

[**BackupPolicy**](BackupPolicy.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

