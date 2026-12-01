# CustomFieldsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**addFieldToProject**](CustomFieldsApi.md#addfieldtoproject) | **POST** /api/v1/projects/{project_id}/custom-fields/{field_id}/add | Add field to project |
| [**adminCreateField**](CustomFieldsApi.md#admincreatefield) | **POST** /api/v1/admin/custom-fields | Admin create field |
| [**adminDeleteField**](CustomFieldsApi.md#admindeletefield) | **DELETE** /api/v1/admin/custom-fields/{field_id} | Admin delete field |
| [**adminGetField**](CustomFieldsApi.md#admingetfield) | **GET** /api/v1/admin/custom-fields/{field_id} | Admin get field |
| [**adminListFields**](CustomFieldsApi.md#adminlistfields) | **GET** /api/v1/admin/custom-fields | Admin list fields |
| [**adminUpdateField**](CustomFieldsApi.md#adminupdatefield) | **PUT** /api/v1/admin/custom-fields/{field_id} | Admin update field |
| [**createFieldCompat**](CustomFieldsApi.md#createfieldcompat) | **POST** /api/v1/projects/{project_id}/custom-fields | Create field compat |
| [**deleteFieldCompat**](CustomFieldsApi.md#deletefieldcompat) | **DELETE** /api/v1/projects/{project_id}/custom-fields/{field_id} | Delete field compat |
| [**getField**](CustomFieldsApi.md#getfield) | **GET** /api/v1/projects/{project_id}/custom-fields/{field_id} | Get field |
| [**listAvailable**](CustomFieldsApi.md#listavailable) | **GET** /api/v1/projects/{project_id}/custom-fields/available | List available |
| [**listFields**](CustomFieldsApi.md#listfields) | **GET** /api/v1/projects/{project_id}/custom-fields | List fields |
| [**updateFieldCompat**](CustomFieldsApi.md#updatefieldcompat) | **PUT** /api/v1/projects/{project_id}/custom-fields/{field_id} | Update field compat |
| [**upsertOverride**](CustomFieldsApi.md#upsertoverride) | **PUT** /api/v1/projects/{project_id}/custom-fields/{field_id}/override | Upsert override |



## addFieldToProject

> CustomField addFieldToProject(projectId, fieldId, addFieldToProject)

Add field to project

### Example

```ts
import {
  Configuration,
  CustomFieldsApi,
} from '@vulyk/client';
import type { AddFieldToProjectRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CustomFieldsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    fieldId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // AddFieldToProject
    addFieldToProject: ...,
  } satisfies AddFieldToProjectRequest;

  try {
    const data = await api.addFieldToProject(body);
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
| **fieldId** | `string` |  | [Defaults to `undefined`] |
| **addFieldToProject** | [AddFieldToProject](AddFieldToProject.md) |  | |

### Return type

[**CustomField**](CustomField.md)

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


## adminCreateField

> CustomFieldDefinitionDetail adminCreateField(createCustomFieldDefinition)

Admin create field

### Example

```ts
import {
  Configuration,
  CustomFieldsApi,
} from '@vulyk/client';
import type { AdminCreateFieldRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CustomFieldsApi(config);

  const body = {
    // CreateCustomFieldDefinition
    createCustomFieldDefinition: ...,
  } satisfies AdminCreateFieldRequest;

  try {
    const data = await api.adminCreateField(body);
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
| **createCustomFieldDefinition** | [CreateCustomFieldDefinition](CreateCustomFieldDefinition.md) |  | |

### Return type

[**CustomFieldDefinitionDetail**](CustomFieldDefinitionDetail.md)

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


## adminDeleteField

> adminDeleteField(fieldId)

Admin delete field

### Example

```ts
import {
  Configuration,
  CustomFieldsApi,
} from '@vulyk/client';
import type { AdminDeleteFieldRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CustomFieldsApi(config);

  const body = {
    // string
    fieldId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies AdminDeleteFieldRequest;

  try {
    const data = await api.adminDeleteField(body);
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
| **fieldId** | `string` |  | [Defaults to `undefined`] |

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
| **200** | deleted or deactivated |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## adminGetField

> CustomFieldDefinitionDetail adminGetField(fieldId)

Admin get field

### Example

```ts
import {
  Configuration,
  CustomFieldsApi,
} from '@vulyk/client';
import type { AdminGetFieldRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CustomFieldsApi(config);

  const body = {
    // string
    fieldId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies AdminGetFieldRequest;

  try {
    const data = await api.adminGetField(body);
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
| **fieldId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**CustomFieldDefinitionDetail**](CustomFieldDefinitionDetail.md)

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


## adminListFields

> Array&lt;CustomFieldDefinitionDetail&gt; adminListFields()

Admin list fields

### Example

```ts
import {
  Configuration,
  CustomFieldsApi,
} from '@vulyk/client';
import type { AdminListFieldsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CustomFieldsApi(config);

  try {
    const data = await api.adminListFields();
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

[**Array&lt;CustomFieldDefinitionDetail&gt;**](CustomFieldDefinitionDetail.md)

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


## adminUpdateField

> UpdateFieldResponse adminUpdateField(fieldId, updateCustomFieldDefinition)

Admin update field

### Example

```ts
import {
  Configuration,
  CustomFieldsApi,
} from '@vulyk/client';
import type { AdminUpdateFieldRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CustomFieldsApi(config);

  const body = {
    // string
    fieldId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateCustomFieldDefinition
    updateCustomFieldDefinition: ...,
  } satisfies AdminUpdateFieldRequest;

  try {
    const data = await api.adminUpdateField(body);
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
| **fieldId** | `string` |  | [Defaults to `undefined`] |
| **updateCustomFieldDefinition** | [UpdateCustomFieldDefinition](UpdateCustomFieldDefinition.md) |  | |

### Return type

[**UpdateFieldResponse**](UpdateFieldResponse.md)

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


## createFieldCompat

> CustomField createFieldCompat(projectId, createCustomField)

Create field compat

### Example

```ts
import {
  Configuration,
  CustomFieldsApi,
} from '@vulyk/client';
import type { CreateFieldCompatRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CustomFieldsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateCustomField
    createCustomField: ...,
  } satisfies CreateFieldCompatRequest;

  try {
    const data = await api.createFieldCompat(body);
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
| **createCustomField** | [CreateCustomField](CreateCustomField.md) |  | |

### Return type

[**CustomField**](CustomField.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created (selected scope on this project) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## deleteFieldCompat

> deleteFieldCompat(projectId, fieldId)

Delete field compat

### Example

```ts
import {
  Configuration,
  CustomFieldsApi,
} from '@vulyk/client';
import type { DeleteFieldCompatRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CustomFieldsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    fieldId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteFieldCompatRequest;

  try {
    const data = await api.deleteFieldCompat(body);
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
| **fieldId** | `string` |  | [Defaults to `undefined`] |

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
| **200** | Hidden from project or deactivated |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getField

> CustomField getField(projectId, fieldId)

Get field

### Example

```ts
import {
  Configuration,
  CustomFieldsApi,
} from '@vulyk/client';
import type { GetFieldRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CustomFieldsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    fieldId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetFieldRequest;

  try {
    const data = await api.getField(body);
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
| **fieldId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**CustomField**](CustomField.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Field |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listAvailable

> Array&lt;CustomFieldDefinition&gt; listAvailable(projectId)

List available

### Example

```ts
import {
  Configuration,
  CustomFieldsApi,
} from '@vulyk/client';
import type { ListAvailableRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CustomFieldsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListAvailableRequest;

  try {
    const data = await api.listAvailable(body);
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

[**Array&lt;CustomFieldDefinition&gt;**](CustomFieldDefinition.md)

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


## listFields

> Array&lt;CustomField&gt; listFields(projectId, entity)

List fields

### Example

```ts
import {
  Configuration,
  CustomFieldsApi,
} from '@vulyk/client';
import type { ListFieldsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CustomFieldsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | test_case | requirement (optional)
    entity: entity_example,
  } satisfies ListFieldsRequest;

  try {
    const data = await api.listFields(body);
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
| **entity** | `string` | test_case | requirement | [Optional] [Defaults to `undefined`] |

### Return type

[**Array&lt;CustomField&gt;**](CustomField.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Custom fields |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateFieldCompat

> CustomField updateFieldCompat(projectId, fieldId, updateCustomField)

Update field compat

### Example

```ts
import {
  Configuration,
  CustomFieldsApi,
} from '@vulyk/client';
import type { UpdateFieldCompatRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CustomFieldsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    fieldId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateCustomField
    updateCustomField: ...,
  } satisfies UpdateFieldCompatRequest;

  try {
    const data = await api.updateFieldCompat(body);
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
| **fieldId** | `string` |  | [Defaults to `undefined`] |
| **updateCustomField** | [UpdateCustomField](UpdateCustomField.md) |  | |

### Return type

[**CustomField**](CustomField.md)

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


## upsertOverride

> CustomFieldProjectOverride upsertOverride(projectId, fieldId, upsertProjectFieldOverride)

Upsert override

### Example

```ts
import {
  Configuration,
  CustomFieldsApi,
} from '@vulyk/client';
import type { UpsertOverrideRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new CustomFieldsApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    fieldId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpsertProjectFieldOverride
    upsertProjectFieldOverride: ...,
  } satisfies UpsertOverrideRequest;

  try {
    const data = await api.upsertOverride(body);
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
| **fieldId** | `string` |  | [Defaults to `undefined`] |
| **upsertProjectFieldOverride** | [UpsertProjectFieldOverride](UpsertProjectFieldOverride.md) |  | |

### Return type

[**CustomFieldProjectOverride**](CustomFieldProjectOverride.md)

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

