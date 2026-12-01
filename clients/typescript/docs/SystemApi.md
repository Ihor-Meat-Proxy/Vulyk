# SystemApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**docsHtml**](SystemApi.md#docshtml) | **GET** /api/docs | Docs html |
| [**health**](SystemApi.md#health) | **GET** /health | Health |
| [**openapiJson**](SystemApi.md#openapijson) | **GET** /api/openapi.json | Openapi json |
| [**ready**](SystemApi.md#ready) | **GET** /ready | Ready |
| [**scalarJs**](SystemApi.md#scalarjs) | **GET** /api/docs/assets/scalar.js | Scalar js |



## docsHtml

> docsHtml()

Docs html

### Example

```ts
import {
  Configuration,
  SystemApi,
} from '@vulyk/client';
import type { DocsHtmlRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const api = new SystemApi();

  try {
    const data = await api.docsHtml();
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

`void` (Empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Self-hosted Scalar OpenAPI UI (HTML) |  -  |
| **500** | Internal server error (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## health

> HealthResponse health()

Health

### Example

```ts
import {
  Configuration,
  SystemApi,
} from '@vulyk/client';
import type { HealthRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const api = new SystemApi();

  try {
    const data = await api.health();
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

[**HealthResponse**](HealthResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Liveness probe |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## openapiJson

> openapiJson()

Openapi json

### Example

```ts
import {
  Configuration,
  SystemApi,
} from '@vulyk/client';
import type { OpenapiJsonRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const api = new SystemApi();

  try {
    const data = await api.openapiJson();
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

`void` (Empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OpenAPI 3 document (JSON) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## ready

> ReadyResponse ready()

Ready

### Example

```ts
import {
  Configuration,
  SystemApi,
} from '@vulyk/client';
import type { ReadyRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const api = new SystemApi();

  try {
    const data = await api.ready();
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

[**ReadyResponse**](ReadyResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Readiness probe |  -  |
| **503** | Internal server error (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## scalarJs

> scalarJs()

Scalar js

### Example

```ts
import {
  Configuration,
  SystemApi,
} from '@vulyk/client';
import type { ScalarJsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const api = new SystemApi();

  try {
    const data = await api.scalarJs();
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

`void` (Empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Vendored Scalar API Reference standalone bundle |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

