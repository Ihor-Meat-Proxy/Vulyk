# vulyk_client.PreferencesApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**delete_case_list_columns**](PreferencesApi.md#delete_case_list_columns) | **DELETE** /api/v1/projects/{project_id}/preferences/case-list-columns | Delete case list columns
[**get_case_list_columns**](PreferencesApi.md#get_case_list_columns) | **GET** /api/v1/projects/{project_id}/preferences/case-list-columns | Get case list columns
[**put_case_list_columns**](PreferencesApi.md#put_case_list_columns) | **PUT** /api/v1/projects/{project_id}/preferences/case-list-columns | Put case list columns


# **delete_case_list_columns**
> CaseListColumnsConfig delete_case_list_columns(project_id)

Delete case list columns

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.case_list_columns_config import CaseListColumnsConfig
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
    api_instance = vulyk_client.PreferencesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id

    try:
        # Delete case list columns
        api_response = api_instance.delete_case_list_columns(project_id)
        print("The response of PreferencesApi->delete_case_list_columns:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling PreferencesApi->delete_case_list_columns: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 

### Return type

[**CaseListColumnsConfig**](CaseListColumnsConfig.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Reset to default |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_case_list_columns**
> CaseListColumnsConfig get_case_list_columns(project_id)

Get case list columns

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.case_list_columns_config import CaseListColumnsConfig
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
    api_instance = vulyk_client.PreferencesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id

    try:
        # Get case list columns
        api_response = api_instance.get_case_list_columns(project_id)
        print("The response of PreferencesApi->get_case_list_columns:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling PreferencesApi->get_case_list_columns: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 

### Return type

[**CaseListColumnsConfig**](CaseListColumnsConfig.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Case list column preferences (defaults when unset) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **put_case_list_columns**
> CaseListColumnsConfig put_case_list_columns(project_id, case_list_columns_config)

Put case list columns

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.case_list_columns_config import CaseListColumnsConfig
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
    api_instance = vulyk_client.PreferencesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    case_list_columns_config = vulyk_client.CaseListColumnsConfig() # CaseListColumnsConfig | 

    try:
        # Put case list columns
        api_response = api_instance.put_case_list_columns(project_id, case_list_columns_config)
        print("The response of PreferencesApi->put_case_list_columns:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling PreferencesApi->put_case_list_columns: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **case_list_columns_config** | [**CaseListColumnsConfig**](CaseListColumnsConfig.md)|  | 

### Return type

[**CaseListColumnsConfig**](CaseListColumnsConfig.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Saved preferences |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

