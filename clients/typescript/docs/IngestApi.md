# IngestApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**bulkResults**](IngestApi.md#bulkresultsoperation) | **POST** /api/v1/runs/{id}/results:bulk | Bulk results |
| [**ingest**](IngestApi.md#ingestoperation) | **POST** /api/v1/runs/{id}/ingest | Ingest |
| [**pipelineIngest**](IngestApi.md#pipelineingestoperation) | **POST** /api/v1/projects/{project_id}/ingest | Pipeline ingest |



## bulkResults

> BulkResultsResponse bulkResults(id, bulkResultsRequest)

Bulk results

### Example

```ts
import {
  Configuration,
  IngestApi,
} from '@vulyk/client';
import type { BulkResultsOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new IngestApi(config);

  const body = {
    // string | Run UUID, display_id, or slug
    id: id_example,
    // BulkResultsRequest
    bulkResultsRequest: ...,
  } satisfies BulkResultsOperationRequest;

  try {
    const data = await api.bulkResults(body);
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
| **id** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |
| **bulkResultsRequest** | [BulkResultsRequest](BulkResultsRequest.md) |  | |

### Return type

[**BulkResultsResponse**](BulkResultsResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Bulk insert summary |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## ingest

> IngestResponse ingest(id, ingestRequest)

Ingest

### Example

```ts
import {
  Configuration,
  IngestApi,
} from '@vulyk/client';
import type { IngestOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new IngestApi(config);

  const body = {
    // string | Run UUID, display_id, or slug
    id: id_example,
    // IngestRequest
    ingestRequest: ...,
  } satisfies IngestOperationRequest;

  try {
    const data = await api.ingest(body);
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
| **id** | `string` | Run UUID, display_id, or slug | [Defaults to `undefined`] |
| **ingestRequest** | [IngestRequest](IngestRequest.md) |  | |

### Return type

[**IngestResponse**](IngestResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Ingest summary |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## pipelineIngest

> PipelineIngestResponse pipelineIngest(projectId, pipelineIngestRequest)

Pipeline ingest

### Example

```ts
import {
  Configuration,
  IngestApi,
} from '@vulyk/client';
import type { PipelineIngestOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new IngestApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // PipelineIngestRequest
    pipelineIngestRequest: ...,
  } satisfies PipelineIngestOperationRequest;

  try {
    const data = await api.pipelineIngest(body);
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
| **pipelineIngestRequest** | [PipelineIngestRequest](PipelineIngestRequest.md) |  | |

### Return type

[**PipelineIngestResponse**](PipelineIngestResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Pipeline ingest |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

