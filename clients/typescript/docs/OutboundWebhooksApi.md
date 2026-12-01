# OutboundWebhooksApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createEndpoint**](OutboundWebhooksApi.md#createendpoint) | **POST** /api/v1/projects/{project_id}/outbound-webhooks | Create endpoint |
| [**deleteEndpoint**](OutboundWebhooksApi.md#deleteendpoint) | **DELETE** /api/v1/projects/{project_id}/outbound-webhooks/{id} | Delete endpoint |
| [**getEndpoint**](OutboundWebhooksApi.md#getendpoint) | **GET** /api/v1/projects/{project_id}/outbound-webhooks/{id} | Get endpoint |
| [**listDeliveries**](OutboundWebhooksApi.md#listdeliveries) | **GET** /api/v1/projects/{project_id}/outbound-webhooks/{id}/deliveries | List deliveries |
| [**listEndpoints**](OutboundWebhooksApi.md#listendpoints) | **GET** /api/v1/projects/{project_id}/outbound-webhooks | List endpoints |
| [**redeliverDelivery**](OutboundWebhooksApi.md#redeliverdelivery) | **POST** /api/v1/projects/{project_id}/outbound-webhooks/deliveries/{delivery_id}/redeliver | Redeliver delivery |
| [**testEndpoint**](OutboundWebhooksApi.md#testendpoint) | **POST** /api/v1/projects/{project_id}/outbound-webhooks/{id}/test | Test endpoint |
| [**updateEndpoint**](OutboundWebhooksApi.md#updateendpoint) | **PUT** /api/v1/projects/{project_id}/outbound-webhooks/{id} | Update endpoint |



## createEndpoint

> CreateOutboundWebhookResponse createEndpoint(projectId, createOutboundWebhook)

Create endpoint

### Example

```ts
import {
  Configuration,
  OutboundWebhooksApi,
} from '@vulyk/client';
import type { CreateEndpointRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OutboundWebhooksApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateOutboundWebhook
    createOutboundWebhook: ...,
  } satisfies CreateEndpointRequest;

  try {
    const data = await api.createEndpoint(body);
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
| **createOutboundWebhook** | [CreateOutboundWebhook](CreateOutboundWebhook.md) |  | |

### Return type

[**CreateOutboundWebhookResponse**](CreateOutboundWebhookResponse.md)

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


## deleteEndpoint

> deleteEndpoint(projectId, id)

Delete endpoint

### Example

```ts
import {
  Configuration,
  OutboundWebhooksApi,
} from '@vulyk/client';
import type { DeleteEndpointRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OutboundWebhooksApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteEndpointRequest;

  try {
    const data = await api.deleteEndpoint(body);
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


## getEndpoint

> OutboundWebhookEndpointPublic getEndpoint(projectId, id)

Get endpoint

### Example

```ts
import {
  Configuration,
  OutboundWebhooksApi,
} from '@vulyk/client';
import type { GetEndpointRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OutboundWebhooksApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetEndpointRequest;

  try {
    const data = await api.getEndpoint(body);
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

### Return type

[**OutboundWebhookEndpointPublic**](OutboundWebhookEndpointPublic.md)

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


## listDeliveries

> PageOutboundWebhookDeliveryPublic listDeliveries(projectId, id, limit, offset)

List deliveries

### Example

```ts
import {
  Configuration,
  OutboundWebhooksApi,
} from '@vulyk/client';
import type { ListDeliveriesRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OutboundWebhooksApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // number
    limit: 789,
    // number
    offset: 789,
  } satisfies ListDeliveriesRequest;

  try {
    const data = await api.listDeliveries(body);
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
| **limit** | `number` |  | [Defaults to `undefined`] |
| **offset** | `number` |  | [Defaults to `undefined`] |

### Return type

[**PageOutboundWebhookDeliveryPublic**](PageOutboundWebhookDeliveryPublic.md)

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


## listEndpoints

> Array&lt;OutboundWebhookEndpointPublic&gt; listEndpoints(projectId)

List endpoints

### Example

```ts
import {
  Configuration,
  OutboundWebhooksApi,
} from '@vulyk/client';
import type { ListEndpointsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OutboundWebhooksApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListEndpointsRequest;

  try {
    const data = await api.listEndpoints(body);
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

[**Array&lt;OutboundWebhookEndpointPublic&gt;**](OutboundWebhookEndpointPublic.md)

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


## redeliverDelivery

> OutboundWebhookDeliveryPublic redeliverDelivery(projectId, deliveryId)

Redeliver delivery

### Example

```ts
import {
  Configuration,
  OutboundWebhooksApi,
} from '@vulyk/client';
import type { RedeliverDeliveryRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OutboundWebhooksApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    deliveryId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies RedeliverDeliveryRequest;

  try {
    const data = await api.redeliverDelivery(body);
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
| **deliveryId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**OutboundWebhookDeliveryPublic**](OutboundWebhookDeliveryPublic.md)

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


## testEndpoint

> OutboundWebhookDeliveryPublic testEndpoint(projectId, id)

Test endpoint

### Example

```ts
import {
  Configuration,
  OutboundWebhooksApi,
} from '@vulyk/client';
import type { TestEndpointRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OutboundWebhooksApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies TestEndpointRequest;

  try {
    const data = await api.testEndpoint(body);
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

### Return type

[**OutboundWebhookDeliveryPublic**](OutboundWebhookDeliveryPublic.md)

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


## updateEndpoint

> CreateOutboundWebhookResponse updateEndpoint(projectId, id, updateOutboundWebhook)

Update endpoint

### Example

```ts
import {
  Configuration,
  OutboundWebhooksApi,
} from '@vulyk/client';
import type { UpdateEndpointRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OutboundWebhooksApi(config);

  const body = {
    // string
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateOutboundWebhook
    updateOutboundWebhook: ...,
  } satisfies UpdateEndpointRequest;

  try {
    const data = await api.updateEndpoint(body);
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
| **updateOutboundWebhook** | [UpdateOutboundWebhook](UpdateOutboundWebhook.md) |  | |

### Return type

[**CreateOutboundWebhookResponse**](CreateOutboundWebhookResponse.md)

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

