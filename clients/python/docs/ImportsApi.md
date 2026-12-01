# vulyk_client.ImportsApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**list_importers**](ImportsApi.md#list_importers) | **GET** /api/v1/importers | List importers
[**preview_import**](ImportsApi.md#preview_import) | **POST** /api/v1/projects/{project_id}/imports:preview | Preview import
[**run_import**](ImportsApi.md#run_import) | **POST** /api/v1/projects/{project_id}/imports | Run import


# **list_importers**
> List[ImporterInfo] list_importers()

List importers

### Example


```python
import vulyk_client
from vulyk_client.models.importer_info import ImporterInfo
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)


# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.ImportsApi(api_client)

    try:
        # List importers
        api_response = api_instance.list_importers()
        print("The response of ImportsApi->list_importers:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ImportsApi->list_importers: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**List[ImporterInfo]**](ImporterInfo.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **preview_import**
> ImportPreview preview_import(project_id, import_preview_request)

Preview import

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.import_preview import ImportPreview
from vulyk_client.models.import_preview_request import ImportPreviewRequest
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
    api_instance = vulyk_client.ImportsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    import_preview_request = vulyk_client.ImportPreviewRequest() # ImportPreviewRequest | 

    try:
        # Preview import
        api_response = api_instance.preview_import(project_id, import_preview_request)
        print("The response of ImportsApi->preview_import:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ImportsApi->preview_import: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **import_preview_request** | [**ImportPreviewRequest**](ImportPreviewRequest.md)|  | 

### Return type

[**ImportPreview**](ImportPreview.md)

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

# **run_import**
> run_import(project_id, import_run_request)

Run import

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.import_run_request import ImportRunRequest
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
    api_instance = vulyk_client.ImportsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    import_run_request = vulyk_client.ImportRunRequest() # ImportRunRequest | 

    try:
        # Run import
        api_instance.run_import(project_id, import_run_request)
    except Exception as e:
        print("Exception when calling ImportsApi->run_import: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **import_run_request** | [**ImportRunRequest**](ImportRunRequest.md)|  | 

### Return type

void (empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: Not defined

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Import report or dry-run preview |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

