# vulyk_client.DatasetsApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**bind_case_dataset**](DatasetsApi.md#bind_case_dataset) | **PUT** /api/v1/projects/{project_id}/cases/{case_id}/dataset | Bind case dataset
[**create_dataset**](DatasetsApi.md#create_dataset) | **POST** /api/v1/projects/{project_id}/datasets | Create dataset
[**delete_dataset**](DatasetsApi.md#delete_dataset) | **DELETE** /api/v1/projects/{project_id}/datasets/{dataset_id} | Delete dataset
[**get_case_dataset**](DatasetsApi.md#get_case_dataset) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/dataset | Get case dataset
[**get_dataset**](DatasetsApi.md#get_dataset) | **GET** /api/v1/projects/{project_id}/datasets/{dataset_id} | Get dataset
[**list_datasets**](DatasetsApi.md#list_datasets) | **GET** /api/v1/projects/{project_id}/datasets | List datasets
[**unbind_case_dataset**](DatasetsApi.md#unbind_case_dataset) | **DELETE** /api/v1/projects/{project_id}/cases/{case_id}/dataset | Unbind case dataset
[**update_dataset**](DatasetsApi.md#update_dataset) | **PUT** /api/v1/projects/{project_id}/datasets/{dataset_id} | Update dataset


# **bind_case_dataset**
> CaseDatasetBinding bind_case_dataset(project_id, case_id, bind_case_dataset)

Bind case dataset

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.bind_case_dataset import BindCaseDataset
from vulyk_client.models.case_dataset_binding import CaseDatasetBinding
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
    api_instance = vulyk_client.DatasetsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    bind_case_dataset = vulyk_client.BindCaseDataset() # BindCaseDataset | 

    try:
        # Bind case dataset
        api_response = api_instance.bind_case_dataset(project_id, case_id, bind_case_dataset)
        print("The response of DatasetsApi->bind_case_dataset:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling DatasetsApi->bind_case_dataset: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **case_id** | **UUID**|  | 
 **bind_case_dataset** | [**BindCaseDataset**](BindCaseDataset.md)|  | 

### Return type

[**CaseDatasetBinding**](CaseDatasetBinding.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Bound |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **create_dataset**
> DatasetDetail create_dataset(project_id, create_dataset)

Create dataset

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.create_dataset import CreateDataset
from vulyk_client.models.dataset_detail import DatasetDetail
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
    api_instance = vulyk_client.DatasetsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    create_dataset = vulyk_client.CreateDataset() # CreateDataset | 

    try:
        # Create dataset
        api_response = api_instance.create_dataset(project_id, create_dataset)
        print("The response of DatasetsApi->create_dataset:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling DatasetsApi->create_dataset: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **create_dataset** | [**CreateDataset**](CreateDataset.md)|  | 

### Return type

[**DatasetDetail**](DatasetDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Created |  -  |
**409** | Conflict (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **delete_dataset**
> delete_dataset(project_id, dataset_id)

Delete dataset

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
    api_instance = vulyk_client.DatasetsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    dataset_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # Delete dataset
        api_instance.delete_dataset(project_id, dataset_id)
    except Exception as e:
        print("Exception when calling DatasetsApi->delete_dataset: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **dataset_id** | **UUID**|  | 

### Return type

void (empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**204** | Deleted |  -  |
**409** | Conflict (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_case_dataset**
> CaseDatasetBinding get_case_dataset(project_id, case_id)

Get case dataset

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.case_dataset_binding import CaseDatasetBinding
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
    api_instance = vulyk_client.DatasetsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # Get case dataset
        api_response = api_instance.get_case_dataset(project_id, case_id)
        print("The response of DatasetsApi->get_case_dataset:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling DatasetsApi->get_case_dataset: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **case_id** | **UUID**|  | 

### Return type

[**CaseDatasetBinding**](CaseDatasetBinding.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Case dataset binding |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_dataset**
> DatasetDetail get_dataset(project_id, dataset_id)

Get dataset

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.dataset_detail import DatasetDetail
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
    api_instance = vulyk_client.DatasetsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    dataset_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # Get dataset
        api_response = api_instance.get_dataset(project_id, dataset_id)
        print("The response of DatasetsApi->get_dataset:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling DatasetsApi->get_dataset: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **dataset_id** | **UUID**|  | 

### Return type

[**DatasetDetail**](DatasetDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Dataset with parameters and rows |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_datasets**
> List[DatasetSummary] list_datasets(project_id)

List datasets

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.dataset_summary import DatasetSummary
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
    api_instance = vulyk_client.DatasetsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # List datasets
        api_response = api_instance.list_datasets(project_id)
        print("The response of DatasetsApi->list_datasets:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling DatasetsApi->list_datasets: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 

### Return type

[**List[DatasetSummary]**](DatasetSummary.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Datasets with usage counts |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **unbind_case_dataset**
> unbind_case_dataset(project_id, case_id)

Unbind case dataset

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
    api_instance = vulyk_client.DatasetsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # Unbind case dataset
        api_instance.unbind_case_dataset(project_id, case_id)
    except Exception as e:
        print("Exception when calling DatasetsApi->unbind_case_dataset: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **case_id** | **UUID**|  | 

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
**204** | Unbound |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **update_dataset**
> DatasetDetail update_dataset(project_id, dataset_id, update_dataset)

Update dataset

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.dataset_detail import DatasetDetail
from vulyk_client.models.update_dataset import UpdateDataset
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
    api_instance = vulyk_client.DatasetsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    dataset_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    update_dataset = vulyk_client.UpdateDataset() # UpdateDataset | 

    try:
        # Update dataset
        api_response = api_instance.update_dataset(project_id, dataset_id, update_dataset)
        print("The response of DatasetsApi->update_dataset:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling DatasetsApi->update_dataset: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **dataset_id** | **UUID**|  | 
 **update_dataset** | [**UpdateDataset**](UpdateDataset.md)|  | 

### Return type

[**DatasetDetail**](DatasetDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated |  -  |
**409** | Conflict (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

