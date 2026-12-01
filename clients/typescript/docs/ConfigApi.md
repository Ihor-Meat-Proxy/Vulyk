# ConfigApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**exportConfig**](ConfigApi.md#exportconfig) | **POST** /api/v1/admin/config/export | Export config |
| [**importConfig**](ConfigApi.md#importconfig) | **POST** /api/v1/admin/config/import | Import config |
| [**importPreviewAdminConfig**](ConfigApi.md#importpreviewadminconfig) | **POST** /api/v1/admin/config/import/preview | Import preview |



## exportConfig

> ConfigBundle exportConfig(configExportRequest)

Export config

### Example

```ts
import {
  Configuration,
  ConfigApi,
} from '@vulyk/client';
import type { ExportConfigRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ConfigApi(config);

  const body = {
    // ConfigExportRequest
    configExportRequest: ...,
  } satisfies ExportConfigRequest;

  try {
    const data = await api.exportConfig(body);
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
| **configExportRequest** | [ConfigExportRequest](ConfigExportRequest.md) |  | |

### Return type

[**ConfigBundle**](ConfigBundle.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Config bundle JSON |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## importConfig

> ConfigImportPreview importConfig(configImportRequest)

Import config

### Example

```ts
import {
  Configuration,
  ConfigApi,
} from '@vulyk/client';
import type { ImportConfigRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ConfigApi(config);

  const body = {
    // ConfigImportRequest
    configImportRequest: ...,
  } satisfies ImportConfigRequest;

  try {
    const data = await api.importConfig(body);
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
| **configImportRequest** | [ConfigImportRequest](ConfigImportRequest.md) |  | |

### Return type

[**ConfigImportPreview**](ConfigImportPreview.md)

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


## importPreviewAdminConfig

> ConfigImportPreview importPreviewAdminConfig(configImportRequest)

Import preview

### Example

```ts
import {
  Configuration,
  ConfigApi,
} from '@vulyk/client';
import type { ImportPreviewAdminConfigRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ConfigApi(config);

  const body = {
    // ConfigImportRequest
    configImportRequest: ...,
  } satisfies ImportPreviewAdminConfigRequest;

  try {
    const data = await api.importPreviewAdminConfig(body);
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
| **configImportRequest** | [ConfigImportRequest](ConfigImportRequest.md) |  | |

### Return type

[**ConfigImportPreview**](ConfigImportPreview.md)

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

