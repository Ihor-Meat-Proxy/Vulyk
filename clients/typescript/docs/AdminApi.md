# AdminApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**applyRollback**](AdminApi.md#applyrollbackoperation) | **POST** /api/v1/admin/updates/rollback | Apply rollback |
| [**applyUpdate**](AdminApi.md#applyupdateoperation) | **POST** /api/v1/admin/updates/apply | Apply update |
| [**checkUpdates**](AdminApi.md#checkupdates) | **POST** /api/v1/admin/updates/check | Check updates |
| [**createIntegrationAdminIntegrations**](AdminApi.md#createintegrationadminintegrations) | **POST** /api/v1/admin/integrations | Create integration |
| [**createInvite**](AdminApi.md#createinviteoperation) | **POST** /api/v1/admin/invites | Create invite |
| [**deleteIntegrationAdminIntegrations**](AdminApi.md#deleteintegrationadminintegrations) | **DELETE** /api/v1/admin/integrations/{id} | Delete integration |
| [**deleteSampleData**](AdminApi.md#deletesampledata) | **DELETE** /api/v1/admin/sample-data | Delete sample data |
| [**downloadVersionBackup**](AdminApi.md#downloadversionbackup) | **GET** /api/v1/admin/updates/version-backups/{backup_id}/download | Download version backup |
| [**getJobAdminUpdatesJobs**](AdminApi.md#getjobadminupdatesjobs) | **GET** /api/v1/admin/updates/jobs/{job_id} | Get job |
| [**getPrefs**](AdminApi.md#getprefs) | **GET** /api/v1/admin/updates/preferences | Get prefs |
| [**getSampleData**](AdminApi.md#getsampledata) | **GET** /api/v1/admin/sample-data | Get sample data |
| [**getSettings**](AdminApi.md#getsettings) | **GET** /api/v1/admin/settings | Get settings |
| [**getUpdates**](AdminApi.md#getupdates) | **GET** /api/v1/admin/updates | Get updates |
| [**listAuditEvents**](AdminApi.md#listauditevents) | **GET** /api/v1/admin/audit-events | List audit events |
| [**listIntegrationsAdminIntegrations**](AdminApi.md#listintegrationsadminintegrations) | **GET** /api/v1/admin/integrations | List integrations |
| [**listInvites**](AdminApi.md#listinvites) | **GET** /api/v1/admin/invites | List invites |
| [**listJobs**](AdminApi.md#listjobs) | **GET** /api/v1/admin/updates/jobs | List jobs |
| [**listProviders**](AdminApi.md#listproviders) | **GET** /api/v1/admin/sso/providers | List providers |
| [**listVersionBackups**](AdminApi.md#listversionbackups) | **GET** /api/v1/admin/updates/version-backups | List version backups |
| [**patchProvider**](AdminApi.md#patchprovider) | **PATCH** /api/v1/admin/sso/providers/{id} | PATCH is retained as a compatibility alias and is documented separately so the OpenAPI contract exactly matches the Axum method table. |
| [**putPrefs**](AdminApi.md#putprefs) | **PUT** /api/v1/admin/updates/preferences | Put prefs |
| [**putSettings**](AdminApi.md#putsettings) | **PUT** /api/v1/admin/settings | Put settings |
| [**reseedSampleData**](AdminApi.md#reseedsampledataoperation) | **POST** /api/v1/admin/sample-data/reseed | Reseed sample data |
| [**revokeInvite**](AdminApi.md#revokeinvite) | **DELETE** /api/v1/admin/invites/{id} | Revoke invite |
| [**updateProvider**](AdminApi.md#updateprovider) | **PUT** /api/v1/admin/sso/providers/{id} | Update provider |



## applyRollback

> ApplyUpdateResponse applyRollback(applyRollbackRequest)

Apply rollback

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { ApplyRollbackOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // ApplyRollbackRequest
    applyRollbackRequest: ...,
  } satisfies ApplyRollbackOperationRequest;

  try {
    const data = await api.applyRollback(body);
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
| **applyRollbackRequest** | [ApplyRollbackRequest](ApplyRollbackRequest.md) |  | |

### Return type

[**ApplyUpdateResponse**](ApplyUpdateResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **202** | Response |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## applyUpdate

> ApplyUpdateResponse applyUpdate(applyUpdateRequest)

Apply update

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { ApplyUpdateOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // ApplyUpdateRequest
    applyUpdateRequest: ...,
  } satisfies ApplyUpdateOperationRequest;

  try {
    const data = await api.applyUpdate(body);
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
| **applyUpdateRequest** | [ApplyUpdateRequest](ApplyUpdateRequest.md) |  | |

### Return type

[**ApplyUpdateResponse**](ApplyUpdateResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **202** | Response |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## checkUpdates

> UpdatesStatus checkUpdates(force)

Check updates

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { CheckUpdatesRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // boolean | Bypass auto-check backoff (optional)
    force: true,
  } satisfies CheckUpdatesRequest;

  try {
    const data = await api.checkUpdates(body);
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
| **force** | `boolean` | Bypass auto-check backoff | [Optional] [Defaults to `undefined`] |

### Return type

[**UpdatesStatus**](UpdatesStatus.md)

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


## createIntegrationAdminIntegrations

> IntegrationSetting createIntegrationAdminIntegrations(upsertIntegrationSetting)

Create integration

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { CreateIntegrationAdminIntegrationsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // UpsertIntegrationSetting
    upsertIntegrationSetting: ...,
  } satisfies CreateIntegrationAdminIntegrationsRequest;

  try {
    const data = await api.createIntegrationAdminIntegrations(body);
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
| **upsertIntegrationSetting** | [UpsertIntegrationSetting](UpsertIntegrationSetting.md) |  | |

### Return type

[**IntegrationSetting**](IntegrationSetting.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created integration setting |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## createInvite

> CreateInviteResponse createInvite(createInviteRequest)

Create invite

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { CreateInviteOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // CreateInviteRequest
    createInviteRequest: ...,
  } satisfies CreateInviteOperationRequest;

  try {
    const data = await api.createInvite(body);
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
| **createInviteRequest** | [CreateInviteRequest](CreateInviteRequest.md) |  | |

### Return type

[**CreateInviteResponse**](CreateInviteResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created invite (token shown once) |  -  |
| **403** | Forbidden (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## deleteIntegrationAdminIntegrations

> deleteIntegrationAdminIntegrations(id)

Delete integration

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { DeleteIntegrationAdminIntegrationsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // string | Integration setting id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteIntegrationAdminIntegrationsRequest;

  try {
    const data = await api.deleteIntegrationAdminIntegrations(body);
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
| **id** | `string` | Integration setting id | [Defaults to `undefined`] |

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


## deleteSampleData

> SampleDataSummary deleteSampleData()

Delete sample data

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { DeleteSampleDataRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  try {
    const data = await api.deleteSampleData();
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

[**SampleDataSummary**](SampleDataSummary.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Sample data removed |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |
| **403** | Forbidden (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## downloadVersionBackup

> downloadVersionBackup(backupId)

Download version backup

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { DownloadVersionBackupRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // string
    backupId: backupId_example,
  } satisfies DownloadVersionBackupRequest;

  try {
    const data = await api.downloadVersionBackup(body);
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
| **backupId** | `string` |  | [Defaults to `undefined`] |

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
| **200** | gzip tarball of the version backup bundle |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getJobAdminUpdatesJobs

> UpdateJobPublic getJobAdminUpdatesJobs(jobId)

Get job

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { GetJobAdminUpdatesJobsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // string
    jobId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetJobAdminUpdatesJobsRequest;

  try {
    const data = await api.getJobAdminUpdatesJobs(body);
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
| **jobId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**UpdateJobPublic**](UpdateJobPublic.md)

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


## getPrefs

> UpdatesPreferences getPrefs()

Get prefs

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { GetPrefsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  try {
    const data = await api.getPrefs();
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

[**UpdatesPreferences**](UpdatesPreferences.md)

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


## getSampleData

> SampleDataStatus getSampleData()

Get sample data

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { GetSampleDataRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  try {
    const data = await api.getSampleData();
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

[**SampleDataStatus**](SampleDataStatus.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Sample data status |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |
| **403** | Forbidden (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getSettings

> InstanceSettings getSettings()

Get settings

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { GetSettingsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  try {
    const data = await api.getSettings();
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

[**InstanceSettings**](InstanceSettings.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Instance settings |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getUpdates

> UpdatesStatus getUpdates()

Get updates

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { GetUpdatesRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  try {
    const data = await api.getUpdates();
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

[**UpdatesStatus**](UpdatesStatus.md)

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


## listAuditEvents

> PageAuditEvent listAuditEvents(action, actorUserId, resourceType, resourceId, since, until, from, to, limit, offset)

List audit events

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { ListAuditEventsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // string | Exact action match (e.g. `instance.rollback`, `user.create`). (optional)
    action: action_example,
    // string | Filter by acting user id. (optional)
    actorUserId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Filter by resource_type (exact). (optional)
    resourceType: resourceType_example,
    // string | Filter by resource_id (exact; typically used with resource_type). (optional)
    resourceId: resourceId_example,
    // Date | Inclusive lower bound on `created_at` (alias: `from`). (optional)
    since: 2013-10-20T19:20:30+01:00,
    // Date | Inclusive upper bound on `created_at` (alias: `to`). (optional)
    until: 2013-10-20T19:20:30+01:00,
    // Date | Alias for `since`. (optional)
    from: 2013-10-20T19:20:30+01:00,
    // Date | Alias for `until`. (optional)
    to: 2013-10-20T19:20:30+01:00,
    // number | Max rows (default 50, max 500). (optional)
    limit: 789,
    // number | Rows to skip (default 0). (optional)
    offset: 789,
  } satisfies ListAuditEventsRequest;

  try {
    const data = await api.listAuditEvents(body);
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
| **action** | `string` | Exact action match (e.g. &#x60;instance.rollback&#x60;, &#x60;user.create&#x60;). | [Optional] [Defaults to `undefined`] |
| **actorUserId** | `string` | Filter by acting user id. | [Optional] [Defaults to `undefined`] |
| **resourceType** | `string` | Filter by resource_type (exact). | [Optional] [Defaults to `undefined`] |
| **resourceId** | `string` | Filter by resource_id (exact; typically used with resource_type). | [Optional] [Defaults to `undefined`] |
| **since** | `Date` | Inclusive lower bound on &#x60;created_at&#x60; (alias: &#x60;from&#x60;). | [Optional] [Defaults to `undefined`] |
| **until** | `Date` | Inclusive upper bound on &#x60;created_at&#x60; (alias: &#x60;to&#x60;). | [Optional] [Defaults to `undefined`] |
| **from** | `Date` | Alias for &#x60;since&#x60;. | [Optional] [Defaults to `undefined`] |
| **to** | `Date` | Alias for &#x60;until&#x60;. | [Optional] [Defaults to `undefined`] |
| **limit** | `number` | Max rows (default 50, max 500). | [Optional] [Defaults to `undefined`] |
| **offset** | `number` | Rows to skip (default 0). | [Optional] [Defaults to `undefined`] |

### Return type

[**PageAuditEvent**](PageAuditEvent.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Paginated audit events (newest first) |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |
| **403** | Forbidden (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listIntegrationsAdminIntegrations

> Array&lt;IntegrationSetting&gt; listIntegrationsAdminIntegrations()

List integrations

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { ListIntegrationsAdminIntegrationsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  try {
    const data = await api.listIntegrationsAdminIntegrations();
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

[**Array&lt;IntegrationSetting&gt;**](IntegrationSetting.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Integration settings placeholders |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listInvites

> Array&lt;InvitePublic&gt; listInvites(status)

List invites

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { ListInvitesRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // string | pending (default) | accepted | all (optional)
    status: status_example,
  } satisfies ListInvitesRequest;

  try {
    const data = await api.listInvites(body);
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
| **status** | `string` | pending (default) | accepted | all | [Optional] [Defaults to `undefined`] |

### Return type

[**Array&lt;InvitePublic&gt;**](InvitePublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Invites |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listJobs

> UpdateJobList listJobs()

List jobs

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { ListJobsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  try {
    const data = await api.listJobs();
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

[**UpdateJobList**](UpdateJobList.md)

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


## listProviders

> Array&lt;SsoProviderAdmin&gt; listProviders()

List providers

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { ListProvidersRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  try {
    const data = await api.listProviders();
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

[**Array&lt;SsoProviderAdmin&gt;**](SsoProviderAdmin.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | SSO providers |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listVersionBackups

> VersionBackupList listVersionBackups()

List version backups

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { ListVersionBackupsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  try {
    const data = await api.listVersionBackups();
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

[**VersionBackupList**](VersionBackupList.md)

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


## patchProvider

> SsoProviderAdmin patchProvider(id, updateSsoProviderRequest)

PATCH is retained as a compatibility alias and is documented separately so the OpenAPI contract exactly matches the Axum method table.

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { PatchProviderRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // string | Provider id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateSsoProviderRequest
    updateSsoProviderRequest: ...,
  } satisfies PatchProviderRequest;

  try {
    const data = await api.patchProvider(body);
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
| **id** | `string` | Provider id | [Defaults to `undefined`] |
| **updateSsoProviderRequest** | [UpdateSsoProviderRequest](UpdateSsoProviderRequest.md) |  | |

### Return type

[**SsoProviderAdmin**](SsoProviderAdmin.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated provider |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## putPrefs

> UpdatesPreferences putPrefs(updatePreferencesRequest)

Put prefs

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { PutPrefsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // UpdatePreferencesRequest
    updatePreferencesRequest: ...,
  } satisfies PutPrefsRequest;

  try {
    const data = await api.putPrefs(body);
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
| **updatePreferencesRequest** | [UpdatePreferencesRequest](UpdatePreferencesRequest.md) |  | |

### Return type

[**UpdatesPreferences**](UpdatesPreferences.md)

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


## putSettings

> InstanceSettings putSettings(updateInstanceSettings)

Put settings

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { PutSettingsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // UpdateInstanceSettings
    updateInstanceSettings: ...,
  } satisfies PutSettingsRequest;

  try {
    const data = await api.putSettings(body);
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
| **updateInstanceSettings** | [UpdateInstanceSettings](UpdateInstanceSettings.md) |  | |

### Return type

[**InstanceSettings**](InstanceSettings.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated settings |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## reseedSampleData

> SampleDataStatus reseedSampleData(reseedSampleDataRequest)

Reseed sample data

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { ReseedSampleDataOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // ReseedSampleDataRequest
    reseedSampleDataRequest: ...,
  } satisfies ReseedSampleDataOperationRequest;

  try {
    const data = await api.reseedSampleData(body);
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
| **reseedSampleDataRequest** | [ReseedSampleDataRequest](ReseedSampleDataRequest.md) |  | |

### Return type

[**SampleDataStatus**](SampleDataStatus.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Sample data seeded |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |
| **403** | Forbidden (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## revokeInvite

> revokeInvite(id)

Revoke invite

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { RevokeInviteRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // string | Invite id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies RevokeInviteRequest;

  try {
    const data = await api.revokeInvite(body);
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
| **id** | `string` | Invite id | [Defaults to `undefined`] |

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
| **204** | Revoked |  -  |
| **403** | Forbidden (RFC 9457 problem+json) |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateProvider

> SsoProviderAdmin updateProvider(id, updateSsoProviderRequest)

Update provider

### Example

```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { UpdateProviderRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // string | Provider id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateSsoProviderRequest
    updateSsoProviderRequest: ...,
  } satisfies UpdateProviderRequest;

  try {
    const data = await api.updateProvider(body);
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
| **id** | `string` | Provider id | [Defaults to `undefined`] |
| **updateSsoProviderRequest** | [UpdateSsoProviderRequest](UpdateSsoProviderRequest.md) |  | |

### Return type

[**SsoProviderAdmin**](SsoProviderAdmin.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated provider |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

