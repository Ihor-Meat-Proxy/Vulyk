# vulyk_client.RequirementsApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_requirement**](RequirementsApi.md#create_requirement) | **POST** /api/v1/projects/{project_id}/requirements | Create requirement
[**create_requirement_folder**](RequirementsApi.md#create_requirement_folder) | **POST** /api/v1/projects/{project_id}/requirement-folders | Create requirement folder
[**delete_requirement**](RequirementsApi.md#delete_requirement) | **DELETE** /api/v1/projects/{project_id}/requirements/{id} | Delete requirement
[**delete_requirement_folder**](RequirementsApi.md#delete_requirement_folder) | **DELETE** /api/v1/projects/{project_id}/requirement-folders/{folder_id} | Delete requirement folder
[**get_requirement**](RequirementsApi.md#get_requirement) | **GET** /api/v1/projects/{project_id}/requirements/{id} | Get requirement
[**get_requirement_folder**](RequirementsApi.md#get_requirement_folder) | **GET** /api/v1/projects/{project_id}/requirement-folders/{folder_id} | Get requirement folder
[**link_case**](RequirementsApi.md#link_case) | **POST** /api/v1/projects/{project_id}/requirements:link | Link case
[**list_case_requirements**](RequirementsApi.md#list_case_requirements) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/requirements | List case requirements
[**list_requirement_folders**](RequirementsApi.md#list_requirement_folders) | **GET** /api/v1/projects/{project_id}/requirement-folders | List requirement folders
[**list_requirements**](RequirementsApi.md#list_requirements) | **GET** /api/v1/projects/{project_id}/requirements | List requirements
[**set_requirement_custom_fields**](RequirementsApi.md#set_requirement_custom_fields) | **POST** /api/v1/projects/{project_id}/requirements/{id}/custom-fields | Set requirement custom fields
[**unlink_case**](RequirementsApi.md#unlink_case) | **POST** /api/v1/projects/{project_id}/requirements:unlink | Unlink case
[**update_requirement**](RequirementsApi.md#update_requirement) | **PUT** /api/v1/projects/{project_id}/requirements/{id} | Update requirement
[**update_requirement_folder**](RequirementsApi.md#update_requirement_folder) | **PUT** /api/v1/projects/{project_id}/requirement-folders/{folder_id} | Update requirement folder


# **create_requirement**
> Requirement create_requirement(project_id, create_requirement)

Create requirement

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.create_requirement import CreateRequirement
from vulyk_client.models.requirement import Requirement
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
    api_instance = vulyk_client.RequirementsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    create_requirement = vulyk_client.CreateRequirement() # CreateRequirement | 

    try:
        # Create requirement
        api_response = api_instance.create_requirement(project_id, create_requirement)
        print("The response of RequirementsApi->create_requirement:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RequirementsApi->create_requirement: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **create_requirement** | [**CreateRequirement**](CreateRequirement.md)|  | 

### Return type

[**Requirement**](Requirement.md)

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

# **create_requirement_folder**
> RequirementFolder create_requirement_folder(project_id, create_requirement_folder)

Create requirement folder

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.create_requirement_folder import CreateRequirementFolder
from vulyk_client.models.requirement_folder import RequirementFolder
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
    api_instance = vulyk_client.RequirementsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    create_requirement_folder = vulyk_client.CreateRequirementFolder() # CreateRequirementFolder | 

    try:
        # Create requirement folder
        api_response = api_instance.create_requirement_folder(project_id, create_requirement_folder)
        print("The response of RequirementsApi->create_requirement_folder:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RequirementsApi->create_requirement_folder: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **create_requirement_folder** | [**CreateRequirementFolder**](CreateRequirementFolder.md)|  | 

### Return type

[**RequirementFolder**](RequirementFolder.md)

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

# **delete_requirement**
> delete_requirement(project_id, id)

Delete requirement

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
    api_instance = vulyk_client.RequirementsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Requirement id

    try:
        # Delete requirement
        api_instance.delete_requirement(project_id, id)
    except Exception as e:
        print("Exception when calling RequirementsApi->delete_requirement: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **id** | **UUID**| Requirement id | 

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

# **delete_requirement_folder**
> delete_requirement_folder(project_id, folder_id, on_nonempty=on_nonempty)

Delete requirement folder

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
    api_instance = vulyk_client.RequirementsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    folder_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Requirement folder id
    on_nonempty = 'on_nonempty_example' # str | move_to_parent (default) or delete_requirements (optional)

    try:
        # Delete requirement folder
        api_instance.delete_requirement_folder(project_id, folder_id, on_nonempty=on_nonempty)
    except Exception as e:
        print("Exception when calling RequirementsApi->delete_requirement_folder: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **folder_id** | **UUID**| Requirement folder id | 
 **on_nonempty** | **str**| move_to_parent (default) or delete_requirements | [optional] 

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

# **get_requirement**
> Requirement get_requirement(project_id, id)

Get requirement

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.requirement import Requirement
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
    api_instance = vulyk_client.RequirementsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Requirement id

    try:
        # Get requirement
        api_response = api_instance.get_requirement(project_id, id)
        print("The response of RequirementsApi->get_requirement:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RequirementsApi->get_requirement: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **id** | **UUID**| Requirement id | 

### Return type

[**Requirement**](Requirement.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | OK |  -  |
**404** | Not found (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_requirement_folder**
> RequirementFolder get_requirement_folder(project_id, folder_id)

Get requirement folder

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.requirement_folder import RequirementFolder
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
    api_instance = vulyk_client.RequirementsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    folder_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Requirement folder id

    try:
        # Get requirement folder
        api_response = api_instance.get_requirement_folder(project_id, folder_id)
        print("The response of RequirementsApi->get_requirement_folder:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RequirementsApi->get_requirement_folder: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **folder_id** | **UUID**| Requirement folder id | 

### Return type

[**RequirementFolder**](RequirementFolder.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | OK |  -  |
**404** | Not found (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **link_case**
> CaseRequirementLink link_case(project_id, link_case_requirement)

Link case

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.case_requirement_link import CaseRequirementLink
from vulyk_client.models.link_case_requirement import LinkCaseRequirement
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
    api_instance = vulyk_client.RequirementsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    link_case_requirement = vulyk_client.LinkCaseRequirement() # LinkCaseRequirement | 

    try:
        # Link case
        api_response = api_instance.link_case(project_id, link_case_requirement)
        print("The response of RequirementsApi->link_case:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RequirementsApi->link_case: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **link_case_requirement** | [**LinkCaseRequirement**](LinkCaseRequirement.md)|  | 

### Return type

[**CaseRequirementLink**](CaseRequirementLink.md)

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

# **list_case_requirements**
> List[Requirement] list_case_requirements(project_id, case_id)

List case requirements

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.requirement import Requirement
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
    api_instance = vulyk_client.RequirementsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Case id

    try:
        # List case requirements
        api_response = api_instance.list_case_requirements(project_id, case_id)
        print("The response of RequirementsApi->list_case_requirements:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RequirementsApi->list_case_requirements: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **case_id** | **UUID**| Case id | 

### Return type

[**List[Requirement]**](Requirement.md)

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

# **list_requirement_folders**
> List[RequirementFolder] list_requirement_folders(project_id)

List requirement folders

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.requirement_folder import RequirementFolder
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
    api_instance = vulyk_client.RequirementsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id

    try:
        # List requirement folders
        api_response = api_instance.list_requirement_folders(project_id)
        print("The response of RequirementsApi->list_requirement_folders:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RequirementsApi->list_requirement_folders: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 

### Return type

[**List[RequirementFolder]**](RequirementFolder.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | List requirement folders with recursive requirement_count |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_requirements**
> List[Requirement] list_requirements(project_id, q=q)

List requirements

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.requirement import Requirement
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
    api_instance = vulyk_client.RequirementsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    q = 'q_example' # str | Title search (optional)

    try:
        # List requirements
        api_response = api_instance.list_requirements(project_id, q=q)
        print("The response of RequirementsApi->list_requirements:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RequirementsApi->list_requirements: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **q** | **str**| Title search | [optional] 

### Return type

[**List[Requirement]**](Requirement.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | List requirements |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **set_requirement_custom_fields**
> Requirement set_requirement_custom_fields(project_id, id, set_custom_field_value)

Set requirement custom fields

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.requirement import Requirement
from vulyk_client.models.set_custom_field_value import SetCustomFieldValue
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
    api_instance = vulyk_client.RequirementsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    set_custom_field_value = [vulyk_client.SetCustomFieldValue()] # List[SetCustomFieldValue] | 

    try:
        # Set requirement custom fields
        api_response = api_instance.set_requirement_custom_fields(project_id, id, set_custom_field_value)
        print("The response of RequirementsApi->set_requirement_custom_fields:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RequirementsApi->set_requirement_custom_fields: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **id** | **UUID**|  | 
 **set_custom_field_value** | [**List[SetCustomFieldValue]**](SetCustomFieldValue.md)|  | 

### Return type

[**Requirement**](Requirement.md)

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

# **unlink_case**
> unlink_case(project_id, link_case_requirement)

Unlink case

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.link_case_requirement import LinkCaseRequirement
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
    api_instance = vulyk_client.RequirementsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    link_case_requirement = vulyk_client.LinkCaseRequirement() # LinkCaseRequirement | 

    try:
        # Unlink case
        api_instance.unlink_case(project_id, link_case_requirement)
    except Exception as e:
        print("Exception when calling RequirementsApi->unlink_case: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **link_case_requirement** | [**LinkCaseRequirement**](LinkCaseRequirement.md)|  | 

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
**204** | Unlinked |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **update_requirement**
> Requirement update_requirement(project_id, id, update_requirement)

Update requirement

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.requirement import Requirement
from vulyk_client.models.update_requirement import UpdateRequirement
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
    api_instance = vulyk_client.RequirementsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Requirement id
    update_requirement = vulyk_client.UpdateRequirement() # UpdateRequirement | 

    try:
        # Update requirement
        api_response = api_instance.update_requirement(project_id, id, update_requirement)
        print("The response of RequirementsApi->update_requirement:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RequirementsApi->update_requirement: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **id** | **UUID**| Requirement id | 
 **update_requirement** | [**UpdateRequirement**](UpdateRequirement.md)|  | 

### Return type

[**Requirement**](Requirement.md)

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

# **update_requirement_folder**
> RequirementFolder update_requirement_folder(project_id, folder_id, update_requirement_folder)

Update requirement folder

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.requirement_folder import RequirementFolder
from vulyk_client.models.update_requirement_folder import UpdateRequirementFolder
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
    api_instance = vulyk_client.RequirementsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    folder_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Requirement folder id
    update_requirement_folder = vulyk_client.UpdateRequirementFolder() # UpdateRequirementFolder | 

    try:
        # Update requirement folder
        api_response = api_instance.update_requirement_folder(project_id, folder_id, update_requirement_folder)
        print("The response of RequirementsApi->update_requirement_folder:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RequirementsApi->update_requirement_folder: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **folder_id** | **UUID**| Requirement folder id | 
 **update_requirement_folder** | [**UpdateRequirementFolder**](UpdateRequirementFolder.md)|  | 

### Return type

[**RequirementFolder**](RequirementFolder.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated requirement folder |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

