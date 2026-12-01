# RequirementsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createRequirement**](RequirementsApi.md#createrequirement) | **POST** /api/v1/projects/{project_id}/requirements | Create requirement |
| [**createRequirementFolder**](RequirementsApi.md#createrequirementfolder) | **POST** /api/v1/projects/{project_id}/requirement-folders | Create requirement folder |
| [**deleteRequirement**](RequirementsApi.md#deleterequirement) | **DELETE** /api/v1/projects/{project_id}/requirements/{id} | Delete requirement |
| [**deleteRequirementFolder**](RequirementsApi.md#deleterequirementfolder) | **DELETE** /api/v1/projects/{project_id}/requirement-folders/{folder_id} | Delete requirement folder |
| [**getRequirement**](RequirementsApi.md#getrequirement) | **GET** /api/v1/projects/{project_id}/requirements/{id} | Get requirement |
| [**getRequirementFolder**](RequirementsApi.md#getrequirementfolder) | **GET** /api/v1/projects/{project_id}/requirement-folders/{folder_id} | Get requirement folder |
| [**linkCase**](RequirementsApi.md#linkcase) | **POST** /api/v1/projects/{project_id}/requirements:link | Link case |
| [**listCaseRequirements**](RequirementsApi.md#listcaserequirements) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/requirements | List case requirements |
| [**listRequirementFolders**](RequirementsApi.md#listrequirementfolders) | **GET** /api/v1/projects/{project_id}/requirement-folders | List requirement folders |
| [**listRequirements**](RequirementsApi.md#listrequirements) | **GET** /api/v1/projects/{project_id}/requirements | List requirements |
| [**setRequirementCustomFields**](RequirementsApi.md#setrequirementcustomfields) | **POST** /api/v1/projects/{project_id}/requirements/{id}/custom-fields | Set requirement custom fields |
| [**unlinkCase**](RequirementsApi.md#unlinkcase) | **POST** /api/v1/projects/{project_id}/requirements:unlink | Unlink case |
| [**updateRequirement**](RequirementsApi.md#updaterequirement) | **PUT** /api/v1/projects/{project_id}/requirements/{id} | Update requirement |
| [**updateRequirementFolder**](RequirementsApi.md#updaterequirementfolder) | **PUT** /api/v1/projects/{project_id}/requirement-folders/{folder_id} | Update requirement folder |



## createRequirement

> Requirement createRequirement(projectId, createRequirement)

Create requirement

### Example

```ts
import {
  Configuration,
  RequirementsApi,
} from '@vulyk/client';
import type { CreateRequirementRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RequirementsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateRequirement
    createRequirement: ...,
  } satisfies CreateRequirementRequest;

  try {
    const data = await api.createRequirement(body);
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
| **createRequirement** | [CreateRequirement](CreateRequirement.md) |  | |

### Return type

[**Requirement**](Requirement.md)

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


## createRequirementFolder

> RequirementFolder createRequirementFolder(projectId, createRequirementFolder)

Create requirement folder

### Example

```ts
import {
  Configuration,
  RequirementsApi,
} from '@vulyk/client';
import type { CreateRequirementFolderRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RequirementsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateRequirementFolder
    createRequirementFolder: ...,
  } satisfies CreateRequirementFolderRequest;

  try {
    const data = await api.createRequirementFolder(body);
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
| **createRequirementFolder** | [CreateRequirementFolder](CreateRequirementFolder.md) |  | |

### Return type

[**RequirementFolder**](RequirementFolder.md)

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


## deleteRequirement

> deleteRequirement(projectId, id)

Delete requirement

### Example

```ts
import {
  Configuration,
  RequirementsApi,
} from '@vulyk/client';
import type { DeleteRequirementRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RequirementsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Requirement id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteRequirementRequest;

  try {
    const data = await api.deleteRequirement(body);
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
| **id** | `string` | Requirement id | [Defaults to `undefined`] |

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


## deleteRequirementFolder

> deleteRequirementFolder(projectId, folderId, onNonempty)

Delete requirement folder

### Example

```ts
import {
  Configuration,
  RequirementsApi,
} from '@vulyk/client';
import type { DeleteRequirementFolderRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RequirementsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Requirement folder id
    folderId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | move_to_parent (default) or delete_requirements (optional)
    onNonempty: onNonempty_example,
  } satisfies DeleteRequirementFolderRequest;

  try {
    const data = await api.deleteRequirementFolder(body);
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
| **folderId** | `string` | Requirement folder id | [Defaults to `undefined`] |
| **onNonempty** | `string` | move_to_parent (default) or delete_requirements | [Optional] [Defaults to `undefined`] |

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


## getRequirement

> Requirement getRequirement(projectId, id)

Get requirement

### Example

```ts
import {
  Configuration,
  RequirementsApi,
} from '@vulyk/client';
import type { GetRequirementRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RequirementsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Requirement id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetRequirementRequest;

  try {
    const data = await api.getRequirement(body);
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
| **id** | `string` | Requirement id | [Defaults to `undefined`] |

### Return type

[**Requirement**](Requirement.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getRequirementFolder

> RequirementFolder getRequirementFolder(projectId, folderId)

Get requirement folder

### Example

```ts
import {
  Configuration,
  RequirementsApi,
} from '@vulyk/client';
import type { GetRequirementFolderRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RequirementsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Requirement folder id
    folderId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetRequirementFolderRequest;

  try {
    const data = await api.getRequirementFolder(body);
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
| **folderId** | `string` | Requirement folder id | [Defaults to `undefined`] |

### Return type

[**RequirementFolder**](RequirementFolder.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |
| **404** | Not found (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## linkCase

> CaseRequirementLink linkCase(projectId, linkCaseRequirement)

Link case

### Example

```ts
import {
  Configuration,
  RequirementsApi,
} from '@vulyk/client';
import type { LinkCaseRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RequirementsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // LinkCaseRequirement
    linkCaseRequirement: ...,
  } satisfies LinkCaseRequest;

  try {
    const data = await api.linkCase(body);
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
| **linkCaseRequirement** | [LinkCaseRequirement](LinkCaseRequirement.md) |  | |

### Return type

[**CaseRequirementLink**](CaseRequirementLink.md)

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


## listCaseRequirements

> Array&lt;Requirement&gt; listCaseRequirements(projectId, caseId)

List case requirements

### Example

```ts
import {
  Configuration,
  RequirementsApi,
} from '@vulyk/client';
import type { ListCaseRequirementsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RequirementsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Case id
    caseId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListCaseRequirementsRequest;

  try {
    const data = await api.listCaseRequirements(body);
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

[**Array&lt;Requirement&gt;**](Requirement.md)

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


## listRequirementFolders

> Array&lt;RequirementFolder&gt; listRequirementFolders(projectId)

List requirement folders

### Example

```ts
import {
  Configuration,
  RequirementsApi,
} from '@vulyk/client';
import type { ListRequirementFoldersRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RequirementsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListRequirementFoldersRequest;

  try {
    const data = await api.listRequirementFolders(body);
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

[**Array&lt;RequirementFolder&gt;**](RequirementFolder.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | List requirement folders with recursive requirement_count |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listRequirements

> Array&lt;Requirement&gt; listRequirements(projectId, q)

List requirements

### Example

```ts
import {
  Configuration,
  RequirementsApi,
} from '@vulyk/client';
import type { ListRequirementsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RequirementsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Title search (optional)
    q: q_example,
  } satisfies ListRequirementsRequest;

  try {
    const data = await api.listRequirements(body);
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
| **q** | `string` | Title search | [Optional] [Defaults to `undefined`] |

### Return type

[**Array&lt;Requirement&gt;**](Requirement.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | List requirements |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## setRequirementCustomFields

> Requirement setRequirementCustomFields(projectId, id, setCustomFieldValue)

Set requirement custom fields

### Example

```ts
import {
  Configuration,
  RequirementsApi,
} from '@vulyk/client';
import type { SetRequirementCustomFieldsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RequirementsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // Array<SetCustomFieldValue>
    setCustomFieldValue: ...,
  } satisfies SetRequirementCustomFieldsRequest;

  try {
    const data = await api.setRequirementCustomFields(body);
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
| **id** | `string` |  | [Defaults to `undefined`] |
| **setCustomFieldValue** | `Array<SetCustomFieldValue>` |  | |

### Return type

[**Requirement**](Requirement.md)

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


## unlinkCase

> unlinkCase(projectId, linkCaseRequirement)

Unlink case

### Example

```ts
import {
  Configuration,
  RequirementsApi,
} from '@vulyk/client';
import type { UnlinkCaseRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RequirementsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // LinkCaseRequirement
    linkCaseRequirement: ...,
  } satisfies UnlinkCaseRequest;

  try {
    const data = await api.unlinkCase(body);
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
| **linkCaseRequirement** | [LinkCaseRequirement](LinkCaseRequirement.md) |  | |

### Return type

`void` (Empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: Not defined


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **204** | Unlinked |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateRequirement

> Requirement updateRequirement(projectId, id, updateRequirement)

Update requirement

### Example

```ts
import {
  Configuration,
  RequirementsApi,
} from '@vulyk/client';
import type { UpdateRequirementRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RequirementsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Requirement id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateRequirement
    updateRequirement: ...,
  } satisfies UpdateRequirementRequest;

  try {
    const data = await api.updateRequirement(body);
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
| **id** | `string` | Requirement id | [Defaults to `undefined`] |
| **updateRequirement** | [UpdateRequirement](UpdateRequirement.md) |  | |

### Return type

[**Requirement**](Requirement.md)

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


## updateRequirementFolder

> RequirementFolder updateRequirementFolder(projectId, folderId, updateRequirementFolder)

Update requirement folder

### Example

```ts
import {
  Configuration,
  RequirementsApi,
} from '@vulyk/client';
import type { UpdateRequirementFolderRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new RequirementsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Requirement folder id
    folderId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateRequirementFolder
    updateRequirementFolder: ...,
  } satisfies UpdateRequirementFolderRequest;

  try {
    const data = await api.updateRequirementFolder(body);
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
| **folderId** | `string` | Requirement folder id | [Defaults to `undefined`] |
| **updateRequirementFolder** | [UpdateRequirementFolder](UpdateRequirementFolder.md) |  | |

### Return type

[**RequirementFolder**](RequirementFolder.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated requirement folder |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

