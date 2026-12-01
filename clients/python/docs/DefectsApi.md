# vulyk_client.DefectsApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_defect**](DefectsApi.md#create_defect) | **POST** /api/v1/projects/{project_id}/defects | Create defect
[**get_defect**](DefectsApi.md#get_defect) | **GET** /api/v1/projects/{project_id}/defects/{defect_id} | Get defect
[**link_defect**](DefectsApi.md#link_defect) | **POST** /api/v1/projects/{project_id}/defects:link | Link defect
[**list_defects**](DefectsApi.md#list_defects) | **GET** /api/v1/projects/{project_id}/defects | List defects
[**update_defect**](DefectsApi.md#update_defect) | **PUT** /api/v1/projects/{project_id}/defects/{defect_id} | Update defect


# **create_defect**
> DefectView create_defect(project_id, create_defect_request)

Create defect

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.create_defect_request import CreateDefectRequest
from vulyk_client.models.defect_view import DefectView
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
    api_instance = vulyk_client.DefectsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    create_defect_request = vulyk_client.CreateDefectRequest() # CreateDefectRequest | 

    try:
        # Create defect
        api_response = api_instance.create_defect(project_id, create_defect_request)
        print("The response of DefectsApi->create_defect:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling DefectsApi->create_defect: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **create_defect_request** | [**CreateDefectRequest**](CreateDefectRequest.md)|  | 

### Return type

[**DefectView**](DefectView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Created |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_defect**
> DefectView get_defect(project_id, defect_id)

Get defect

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.defect_view import DefectView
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
    api_instance = vulyk_client.DefectsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    defect_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # Get defect
        api_response = api_instance.get_defect(project_id, defect_id)
        print("The response of DefectsApi->get_defect:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling DefectsApi->get_defect: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **defect_id** | **UUID**|  | 

### Return type

[**DefectView**](DefectView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Defect |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **link_defect**
> DefectView link_defect(project_id, link_defect_request)

Link defect

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.defect_view import DefectView
from vulyk_client.models.link_defect_request import LinkDefectRequest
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
    api_instance = vulyk_client.DefectsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    link_defect_request = vulyk_client.LinkDefectRequest() # LinkDefectRequest | 

    try:
        # Link defect
        api_response = api_instance.link_defect(project_id, link_defect_request)
        print("The response of DefectsApi->link_defect:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling DefectsApi->link_defect: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **link_defect_request** | [**LinkDefectRequest**](LinkDefectRequest.md)|  | 

### Return type

[**DefectView**](DefectView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Linked |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_defects**
> List[DefectView] list_defects(project_id, status=status, case_id=case_id, result_id=result_id, integration_id=integration_id, q=q, limit=limit, offset=offset)

List defects

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.defect_view import DefectView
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
    api_instance = vulyk_client.DefectsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    status = 'status_example' # str |  (optional)
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID |  (optional)
    result_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID |  (optional)
    integration_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID |  (optional)
    q = 'q_example' # str |  (optional)
    limit = 56 # int |  (optional)
    offset = 56 # int |  (optional)

    try:
        # List defects
        api_response = api_instance.list_defects(project_id, status=status, case_id=case_id, result_id=result_id, integration_id=integration_id, q=q, limit=limit, offset=offset)
        print("The response of DefectsApi->list_defects:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling DefectsApi->list_defects: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **status** | **str**|  | [optional] 
 **case_id** | **UUID**|  | [optional] 
 **result_id** | **UUID**|  | [optional] 
 **integration_id** | **UUID**|  | [optional] 
 **q** | **str**|  | [optional] 
 **limit** | **int**|  | [optional] 
 **offset** | **int**|  | [optional] 

### Return type

[**List[DefectView]**](DefectView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Defects |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **update_defect**
> DefectView update_defect(project_id, defect_id, update_defect_request)

Update defect

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.defect_view import DefectView
from vulyk_client.models.update_defect_request import UpdateDefectRequest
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
    api_instance = vulyk_client.DefectsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    defect_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    update_defect_request = vulyk_client.UpdateDefectRequest() # UpdateDefectRequest | 

    try:
        # Update defect
        api_response = api_instance.update_defect(project_id, defect_id, update_defect_request)
        print("The response of DefectsApi->update_defect:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling DefectsApi->update_defect: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **defect_id** | **UUID**|  | 
 **update_defect_request** | [**UpdateDefectRequest**](UpdateDefectRequest.md)|  | 

### Return type

[**DefectView**](DefectView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

