# ImportsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**listImporters**](ImportsApi.md#listimporters) | **GET** /api/v1/importers | List importers |
| [**previewImport**](ImportsApi.md#previewimport) | **POST** /api/v1/projects/{project_id}/imports:preview | Preview import |
| [**runImport**](ImportsApi.md#runimport) | **POST** /api/v1/projects/{project_id}/imports | Run import |



## listImporters

> Array&lt;ImporterInfo&gt; listImporters()

List importers

### Example

```ts
import {
  Configuration,
  ImportsApi,
} from '@vulyk/client';
import type { ListImportersRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const api = new ImportsApi();

  try {
    const data = await api.listImporters();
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

[**Array&lt;ImporterInfo&gt;**](ImporterInfo.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## previewImport

> ImportPreview previewImport(projectId, importPreviewRequest)

Preview import

### Example

```ts
import {
  Configuration,
  ImportsApi,
} from '@vulyk/client';
import type { PreviewImportRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ImportsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // ImportPreviewRequest
    importPreviewRequest: ...,
  } satisfies PreviewImportRequest;

  try {
    const data = await api.previewImport(body);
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
| **importPreviewRequest** | [ImportPreviewRequest](ImportPreviewRequest.md) |  | |

### Return type

[**ImportPreview**](ImportPreview.md)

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


## runImport

> runImport(projectId, importRunRequest)

Run import

### Example

```ts
import {
  Configuration,
  ImportsApi,
} from '@vulyk/client';
import type { RunImportRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new ImportsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // ImportRunRequest
    importRunRequest: ...,
  } satisfies RunImportRequest;

  try {
    const data = await api.runImport(body);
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
| **importRunRequest** | [ImportRunRequest](ImportRunRequest.md) |  | |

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
| **200** | Import report or dry-run preview |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

