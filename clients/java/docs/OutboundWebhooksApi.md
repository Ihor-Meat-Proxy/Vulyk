# OutboundWebhooksApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createEndpoint**](OutboundWebhooksApi.md#createEndpoint) | **POST** /api/v1/projects/{project_id}/outbound-webhooks | Create endpoint |
| [**deleteEndpoint**](OutboundWebhooksApi.md#deleteEndpoint) | **DELETE** /api/v1/projects/{project_id}/outbound-webhooks/{id} | Delete endpoint |
| [**getEndpoint**](OutboundWebhooksApi.md#getEndpoint) | **GET** /api/v1/projects/{project_id}/outbound-webhooks/{id} | Get endpoint |
| [**listDeliveries**](OutboundWebhooksApi.md#listDeliveries) | **GET** /api/v1/projects/{project_id}/outbound-webhooks/{id}/deliveries | List deliveries |
| [**listEndpoints**](OutboundWebhooksApi.md#listEndpoints) | **GET** /api/v1/projects/{project_id}/outbound-webhooks | List endpoints |
| [**redeliverDelivery**](OutboundWebhooksApi.md#redeliverDelivery) | **POST** /api/v1/projects/{project_id}/outbound-webhooks/deliveries/{delivery_id}/redeliver | Redeliver delivery |
| [**testEndpoint**](OutboundWebhooksApi.md#testEndpoint) | **POST** /api/v1/projects/{project_id}/outbound-webhooks/{id}/test | Test endpoint |
| [**updateEndpoint**](OutboundWebhooksApi.md#updateEndpoint) | **PUT** /api/v1/projects/{project_id}/outbound-webhooks/{id} | Update endpoint |


<a id="createEndpoint"></a>
# **createEndpoint**
> CreateOutboundWebhookResponse createEndpoint(projectId, createOutboundWebhook)

Create endpoint

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OutboundWebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OutboundWebhooksApi apiInstance = new OutboundWebhooksApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    CreateOutboundWebhook createOutboundWebhook = new CreateOutboundWebhook(); // CreateOutboundWebhook | 
    try {
      CreateOutboundWebhookResponse result = apiInstance.createEndpoint(projectId, createOutboundWebhook);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OutboundWebhooksApi#createEndpoint");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**|  | |
| **createOutboundWebhook** | [**CreateOutboundWebhook**](CreateOutboundWebhook.md)|  | |

### Return type

[**CreateOutboundWebhookResponse**](CreateOutboundWebhookResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="deleteEndpoint"></a>
# **deleteEndpoint**
> deleteEndpoint(projectId, id)

Delete endpoint

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OutboundWebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OutboundWebhooksApi apiInstance = new OutboundWebhooksApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID id = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.deleteEndpoint(projectId, id);
    } catch (ApiException e) {
      System.err.println("Exception when calling OutboundWebhooksApi#deleteEndpoint");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**|  | |
| **id** | **UUID**|  | |

### Return type

null (empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: Not defined

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **204** | Deleted |  -  |

<a id="getEndpoint"></a>
# **getEndpoint**
> OutboundWebhookEndpointPublic getEndpoint(projectId, id)

Get endpoint

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OutboundWebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OutboundWebhooksApi apiInstance = new OutboundWebhooksApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID id = UUID.randomUUID(); // UUID | 
    try {
      OutboundWebhookEndpointPublic result = apiInstance.getEndpoint(projectId, id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OutboundWebhooksApi#getEndpoint");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**|  | |
| **id** | **UUID**|  | |

### Return type

[**OutboundWebhookEndpointPublic**](OutboundWebhookEndpointPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listDeliveries"></a>
# **listDeliveries**
> PageOutboundWebhookDeliveryPublic listDeliveries(projectId, id, limit, offset)

List deliveries

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OutboundWebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OutboundWebhooksApi apiInstance = new OutboundWebhooksApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID id = UUID.randomUUID(); // UUID | 
    Long limit = 56L; // Long | 
    Long offset = 56L; // Long | 
    try {
      PageOutboundWebhookDeliveryPublic result = apiInstance.listDeliveries(projectId, id, limit, offset);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OutboundWebhooksApi#listDeliveries");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**|  | |
| **id** | **UUID**|  | |
| **limit** | **Long**|  | |
| **offset** | **Long**|  | |

### Return type

[**PageOutboundWebhookDeliveryPublic**](PageOutboundWebhookDeliveryPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listEndpoints"></a>
# **listEndpoints**
> List&lt;OutboundWebhookEndpointPublic&gt; listEndpoints(projectId)

List endpoints

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OutboundWebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OutboundWebhooksApi apiInstance = new OutboundWebhooksApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    try {
      List<OutboundWebhookEndpointPublic> result = apiInstance.listEndpoints(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OutboundWebhooksApi#listEndpoints");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**|  | |

### Return type

[**List&lt;OutboundWebhookEndpointPublic&gt;**](OutboundWebhookEndpointPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="redeliverDelivery"></a>
# **redeliverDelivery**
> OutboundWebhookDeliveryPublic redeliverDelivery(projectId, deliveryId)

Redeliver delivery

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OutboundWebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OutboundWebhooksApi apiInstance = new OutboundWebhooksApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID deliveryId = UUID.randomUUID(); // UUID | 
    try {
      OutboundWebhookDeliveryPublic result = apiInstance.redeliverDelivery(projectId, deliveryId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OutboundWebhooksApi#redeliverDelivery");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**|  | |
| **deliveryId** | **UUID**|  | |

### Return type

[**OutboundWebhookDeliveryPublic**](OutboundWebhookDeliveryPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="testEndpoint"></a>
# **testEndpoint**
> OutboundWebhookDeliveryPublic testEndpoint(projectId, id)

Test endpoint

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OutboundWebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OutboundWebhooksApi apiInstance = new OutboundWebhooksApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID id = UUID.randomUUID(); // UUID | 
    try {
      OutboundWebhookDeliveryPublic result = apiInstance.testEndpoint(projectId, id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OutboundWebhooksApi#testEndpoint");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**|  | |
| **id** | **UUID**|  | |

### Return type

[**OutboundWebhookDeliveryPublic**](OutboundWebhookDeliveryPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="updateEndpoint"></a>
# **updateEndpoint**
> CreateOutboundWebhookResponse updateEndpoint(projectId, id, updateOutboundWebhook)

Update endpoint

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OutboundWebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OutboundWebhooksApi apiInstance = new OutboundWebhooksApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID id = UUID.randomUUID(); // UUID | 
    UpdateOutboundWebhook updateOutboundWebhook = new UpdateOutboundWebhook(); // UpdateOutboundWebhook | 
    try {
      CreateOutboundWebhookResponse result = apiInstance.updateEndpoint(projectId, id, updateOutboundWebhook);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OutboundWebhooksApi#updateEndpoint");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **projectId** | **UUID**|  | |
| **id** | **UUID**|  | |
| **updateOutboundWebhook** | [**UpdateOutboundWebhook**](UpdateOutboundWebhook.md)|  | |

### Return type

[**CreateOutboundWebhookResponse**](CreateOutboundWebhookResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

