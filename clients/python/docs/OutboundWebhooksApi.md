# vulyk_client.OutboundWebhooksApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_endpoint**](OutboundWebhooksApi.md#create_endpoint) | **POST** /api/v1/projects/{project_id}/outbound-webhooks | Create endpoint
[**delete_endpoint**](OutboundWebhooksApi.md#delete_endpoint) | **DELETE** /api/v1/projects/{project_id}/outbound-webhooks/{id} | Delete endpoint
[**get_endpoint**](OutboundWebhooksApi.md#get_endpoint) | **GET** /api/v1/projects/{project_id}/outbound-webhooks/{id} | Get endpoint
[**list_deliveries**](OutboundWebhooksApi.md#list_deliveries) | **GET** /api/v1/projects/{project_id}/outbound-webhooks/{id}/deliveries | List deliveries
[**list_endpoints**](OutboundWebhooksApi.md#list_endpoints) | **GET** /api/v1/projects/{project_id}/outbound-webhooks | List endpoints
[**redeliver_delivery**](OutboundWebhooksApi.md#redeliver_delivery) | **POST** /api/v1/projects/{project_id}/outbound-webhooks/deliveries/{delivery_id}/redeliver | Redeliver delivery
[**test_endpoint**](OutboundWebhooksApi.md#test_endpoint) | **POST** /api/v1/projects/{project_id}/outbound-webhooks/{id}/test | Test endpoint
[**update_endpoint**](OutboundWebhooksApi.md#update_endpoint) | **PUT** /api/v1/projects/{project_id}/outbound-webhooks/{id} | Update endpoint


# **create_endpoint**
> CreateOutboundWebhookResponse create_endpoint(project_id, create_outbound_webhook)

Create endpoint

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.create_outbound_webhook import CreateOutboundWebhook
from vulyk_client.models.create_outbound_webhook_response import CreateOutboundWebhookResponse
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT or API token): bearer_auth
configuration = vulyk_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.OutboundWebhooksApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    create_outbound_webhook = vulyk_client.CreateOutboundWebhook() # CreateOutboundWebhook | 

    try:
        # Create endpoint
        api_response = api_instance.create_endpoint(project_id, create_outbound_webhook)
        print("The response of OutboundWebhooksApi->create_endpoint:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OutboundWebhooksApi->create_endpoint: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **create_outbound_webhook** | [**CreateOutboundWebhook**](CreateOutboundWebhook.md)|  | 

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
**200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **delete_endpoint**
> delete_endpoint(project_id, id)

Delete endpoint

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT or API token): bearer_auth
configuration = vulyk_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.OutboundWebhooksApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # Delete endpoint
        api_instance.delete_endpoint(project_id, id)
    except Exception as e:
        print("Exception when calling OutboundWebhooksApi->delete_endpoint: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **id** | **UUID**|  | 

### Return type

void (empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: Not defined

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**204** | Deleted |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_endpoint**
> OutboundWebhookEndpointPublic get_endpoint(project_id, id)

Get endpoint

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.outbound_webhook_endpoint_public import OutboundWebhookEndpointPublic
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT or API token): bearer_auth
configuration = vulyk_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.OutboundWebhooksApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # Get endpoint
        api_response = api_instance.get_endpoint(project_id, id)
        print("The response of OutboundWebhooksApi->get_endpoint:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OutboundWebhooksApi->get_endpoint: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **id** | **UUID**|  | 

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
**200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_deliveries**
> PageOutboundWebhookDeliveryPublic list_deliveries(project_id, id, limit, offset)

List deliveries

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.page_outbound_webhook_delivery_public import PageOutboundWebhookDeliveryPublic
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT or API token): bearer_auth
configuration = vulyk_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.OutboundWebhooksApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    limit = 56 # int | 
    offset = 56 # int | 

    try:
        # List deliveries
        api_response = api_instance.list_deliveries(project_id, id, limit, offset)
        print("The response of OutboundWebhooksApi->list_deliveries:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OutboundWebhooksApi->list_deliveries: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **id** | **UUID**|  | 
 **limit** | **int**|  | 
 **offset** | **int**|  | 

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
**200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_endpoints**
> List[OutboundWebhookEndpointPublic] list_endpoints(project_id)

List endpoints

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.outbound_webhook_endpoint_public import OutboundWebhookEndpointPublic
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT or API token): bearer_auth
configuration = vulyk_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.OutboundWebhooksApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # List endpoints
        api_response = api_instance.list_endpoints(project_id)
        print("The response of OutboundWebhooksApi->list_endpoints:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OutboundWebhooksApi->list_endpoints: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 

### Return type

[**List[OutboundWebhookEndpointPublic]**](OutboundWebhookEndpointPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **redeliver_delivery**
> OutboundWebhookDeliveryPublic redeliver_delivery(project_id, delivery_id)

Redeliver delivery

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.outbound_webhook_delivery_public import OutboundWebhookDeliveryPublic
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT or API token): bearer_auth
configuration = vulyk_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.OutboundWebhooksApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    delivery_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # Redeliver delivery
        api_response = api_instance.redeliver_delivery(project_id, delivery_id)
        print("The response of OutboundWebhooksApi->redeliver_delivery:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OutboundWebhooksApi->redeliver_delivery: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **delivery_id** | **UUID**|  | 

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
**200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **test_endpoint**
> OutboundWebhookDeliveryPublic test_endpoint(project_id, id)

Test endpoint

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.outbound_webhook_delivery_public import OutboundWebhookDeliveryPublic
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT or API token): bearer_auth
configuration = vulyk_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.OutboundWebhooksApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # Test endpoint
        api_response = api_instance.test_endpoint(project_id, id)
        print("The response of OutboundWebhooksApi->test_endpoint:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OutboundWebhooksApi->test_endpoint: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **id** | **UUID**|  | 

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
**200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **update_endpoint**
> CreateOutboundWebhookResponse update_endpoint(project_id, id, update_outbound_webhook)

Update endpoint

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.create_outbound_webhook_response import CreateOutboundWebhookResponse
from vulyk_client.models.update_outbound_webhook import UpdateOutboundWebhook
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure Bearer authorization (JWT or API token): bearer_auth
configuration = vulyk_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.OutboundWebhooksApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    update_outbound_webhook = vulyk_client.UpdateOutboundWebhook() # UpdateOutboundWebhook | 

    try:
        # Update endpoint
        api_response = api_instance.update_endpoint(project_id, id, update_outbound_webhook)
        print("The response of OutboundWebhooksApi->update_endpoint:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OutboundWebhooksApi->update_endpoint: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **id** | **UUID**|  | 
 **update_outbound_webhook** | [**UpdateOutboundWebhook**](UpdateOutboundWebhook.md)|  | 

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
**200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

