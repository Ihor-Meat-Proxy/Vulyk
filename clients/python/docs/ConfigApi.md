# vulyk_client.ConfigApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**export_config**](ConfigApi.md#export_config) | **POST** /api/v1/admin/config/export | Export config
[**import_config**](ConfigApi.md#import_config) | **POST** /api/v1/admin/config/import | Import config
[**import_preview_admin_config**](ConfigApi.md#import_preview_admin_config) | **POST** /api/v1/admin/config/import/preview | Import preview


# **export_config**
> ConfigBundle export_config(config_export_request)

Export config

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.config_bundle import ConfigBundle
from vulyk_client.models.config_export_request import ConfigExportRequest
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
    api_instance = vulyk_client.ConfigApi(api_client)
    config_export_request = vulyk_client.ConfigExportRequest() # ConfigExportRequest | 

    try:
        # Export config
        api_response = api_instance.export_config(config_export_request)
        print("The response of ConfigApi->export_config:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ConfigApi->export_config: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **config_export_request** | [**ConfigExportRequest**](ConfigExportRequest.md)|  | 

### Return type

[**ConfigBundle**](ConfigBundle.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Config bundle JSON |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **import_config**
> ConfigImportPreview import_config(config_import_request)

Import config

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.config_import_preview import ConfigImportPreview
from vulyk_client.models.config_import_request import ConfigImportRequest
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
    api_instance = vulyk_client.ConfigApi(api_client)
    config_import_request = vulyk_client.ConfigImportRequest() # ConfigImportRequest | 

    try:
        # Import config
        api_response = api_instance.import_config(config_import_request)
        print("The response of ConfigApi->import_config:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ConfigApi->import_config: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **config_import_request** | [**ConfigImportRequest**](ConfigImportRequest.md)|  | 

### Return type

[**ConfigImportPreview**](ConfigImportPreview.md)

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

# **import_preview_admin_config**
> ConfigImportPreview import_preview_admin_config(config_import_request)

Import preview

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.config_import_preview import ConfigImportPreview
from vulyk_client.models.config_import_request import ConfigImportRequest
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
    api_instance = vulyk_client.ConfigApi(api_client)
    config_import_request = vulyk_client.ConfigImportRequest() # ConfigImportRequest | 

    try:
        # Import preview
        api_response = api_instance.import_preview_admin_config(config_import_request)
        print("The response of ConfigApi->import_preview_admin_config:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ConfigApi->import_preview_admin_config: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **config_import_request** | [**ConfigImportRequest**](ConfigImportRequest.md)|  | 

### Return type

[**ConfigImportPreview**](ConfigImportPreview.md)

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

