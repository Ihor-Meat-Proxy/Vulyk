# vulyk_client.ProjectsApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_project**](ProjectsApi.md#create_project) | **POST** /api/v1/projects | Create project
[**delete_project**](ProjectsApi.md#delete_project) | **DELETE** /api/v1/projects/{id} | Delete project
[**get_project**](ProjectsApi.md#get_project) | **GET** /api/v1/projects/{id} | Get project
[**list_projects**](ProjectsApi.md#list_projects) | **GET** /api/v1/projects | List projects
[**update_project**](ProjectsApi.md#update_project) | **PUT** /api/v1/projects/{id} | Update project


# **create_project**
> Project create_project(create_project)

Create project

### Example


```python
import vulyk_client
from vulyk_client.models.create_project import CreateProject
from vulyk_client.models.project import Project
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
    api_instance = vulyk_client.ProjectsApi(api_client)
    create_project = vulyk_client.CreateProject() # CreateProject | 

    try:
        # Create project
        api_response = api_instance.create_project(create_project)
        print("The response of ProjectsApi->create_project:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ProjectsApi->create_project: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **create_project** | [**CreateProject**](CreateProject.md)|  | 

### Return type

[**Project**](Project.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Created project |  -  |
**400** | Bad request (RFC 9457 problem+json) |  -  |
**409** | Conflict (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **delete_project**
> delete_project(id)

Delete project

### Example


```python
import vulyk_client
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
    api_instance = vulyk_client.ProjectsApi(api_client)
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id

    try:
        # Delete project
        api_instance.delete_project(id)
    except Exception as e:
        print("Exception when calling ProjectsApi->delete_project: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **UUID**| Project id | 

### Return type

void (empty response body)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**204** | Deleted |  -  |
**404** | Not found (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_project**
> Project get_project(id)

Get project

### Example


```python
import vulyk_client
from vulyk_client.models.project import Project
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
    api_instance = vulyk_client.ProjectsApi(api_client)
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id

    try:
        # Get project
        api_response = api_instance.get_project(id)
        print("The response of ProjectsApi->get_project:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ProjectsApi->get_project: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **UUID**| Project id | 

### Return type

[**Project**](Project.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Project |  -  |
**404** | Not found (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_projects**
> List[Project] list_projects()

List projects

### Example


```python
import vulyk_client
from vulyk_client.models.project import Project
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
    api_instance = vulyk_client.ProjectsApi(api_client)

    try:
        # List projects
        api_response = api_instance.list_projects()
        print("The response of ProjectsApi->list_projects:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ProjectsApi->list_projects: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**List[Project]**](Project.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | List projects |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **update_project**
> Project update_project(id, update_project)

Update project

### Example


```python
import vulyk_client
from vulyk_client.models.project import Project
from vulyk_client.models.update_project import UpdateProject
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
    api_instance = vulyk_client.ProjectsApi(api_client)
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    update_project = vulyk_client.UpdateProject() # UpdateProject | 

    try:
        # Update project
        api_response = api_instance.update_project(id, update_project)
        print("The response of ProjectsApi->update_project:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ProjectsApi->update_project: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **UUID**| Project id | 
 **update_project** | [**UpdateProject**](UpdateProject.md)|  | 

### Return type

[**Project**](Project.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated project |  -  |
**404** | Not found (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

