# vulyk_client.SuitesApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_suite**](SuitesApi.md#create_suite) | **POST** /api/v1/projects/{project_id}/suites | Create suite
[**delete_suite**](SuitesApi.md#delete_suite) | **DELETE** /api/v1/projects/{project_id}/suites/{suite_id} | Delete suite
[**get_suite**](SuitesApi.md#get_suite) | **GET** /api/v1/projects/{project_id}/suites/{suite_id} | Get suite
[**list_suites_projects_suites**](SuitesApi.md#list_suites_projects_suites) | **GET** /api/v1/projects/{project_id}/suites | List suites
[**update_suite**](SuitesApi.md#update_suite) | **PUT** /api/v1/projects/{project_id}/suites/{suite_id} | Update suite


# **create_suite**
> Suite create_suite(project_id, create_suite)

Create suite

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.create_suite import CreateSuite
from vulyk_client.models.suite import Suite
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
    api_instance = vulyk_client.SuitesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    create_suite = vulyk_client.CreateSuite() # CreateSuite | 

    try:
        # Create suite
        api_response = api_instance.create_suite(project_id, create_suite)
        print("The response of SuitesApi->create_suite:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling SuitesApi->create_suite: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **create_suite** | [**CreateSuite**](CreateSuite.md)|  | 

### Return type

[**Suite**](Suite.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Created suite/folder |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **delete_suite**
> delete_suite(project_id, suite_id, on_nonempty=on_nonempty)

Delete suite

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
    api_instance = vulyk_client.SuitesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    suite_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Suite/folder id
    on_nonempty = 'on_nonempty_example' # str | move_to_parent (default) or delete_cases (optional)

    try:
        # Delete suite
        api_instance.delete_suite(project_id, suite_id, on_nonempty=on_nonempty)
    except Exception as e:
        print("Exception when calling SuitesApi->delete_suite: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **suite_id** | **UUID**| Suite/folder id | 
 **on_nonempty** | **str**| move_to_parent (default) or delete_cases | [optional] 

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

# **get_suite**
> Suite get_suite(project_id, suite_id)

Get suite

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.suite import Suite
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
    api_instance = vulyk_client.SuitesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    suite_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Suite/folder id

    try:
        # Get suite
        api_response = api_instance.get_suite(project_id, suite_id)
        print("The response of SuitesApi->get_suite:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling SuitesApi->get_suite: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **suite_id** | **UUID**| Suite/folder id | 

### Return type

[**Suite**](Suite.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Suite |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_suites_projects_suites**
> List[Suite] list_suites_projects_suites(project_id)

List suites

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.suite import Suite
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
    api_instance = vulyk_client.SuitesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id

    try:
        # List suites
        api_response = api_instance.list_suites_projects_suites(project_id)
        print("The response of SuitesApi->list_suites_projects_suites:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling SuitesApi->list_suites_projects_suites: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 

### Return type

[**List[Suite]**](Suite.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | List suites/folders with recursive case_count |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **update_suite**
> Suite update_suite(project_id, suite_id, update_suite)

Update suite

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.suite import Suite
from vulyk_client.models.update_suite import UpdateSuite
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
    api_instance = vulyk_client.SuitesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    suite_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Suite/folder id
    update_suite = vulyk_client.UpdateSuite() # UpdateSuite | 

    try:
        # Update suite
        api_response = api_instance.update_suite(project_id, suite_id, update_suite)
        print("The response of SuitesApi->update_suite:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling SuitesApi->update_suite: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **suite_id** | **UUID**| Suite/folder id | 
 **update_suite** | [**UpdateSuite**](UpdateSuite.md)|  | 

### Return type

[**Suite**](Suite.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated suite/folder |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

