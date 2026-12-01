# vulyk_client.RunsApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**abandon_run**](RunsApi.md#abandon_run) | **POST** /api/v1/projects/{project_id}/runs/{run_id}/abandon | Abandon run
[**create_result**](RunsApi.md#create_result) | **POST** /api/v1/projects/{project_id}/runs/{run_id}/results/execute | Create result
[**create_run**](RunsApi.md#create_run) | **POST** /api/v1/projects/{project_id}/runs | Create run
[**delete_run**](RunsApi.md#delete_run) | **DELETE** /api/v1/projects/{project_id}/runs/{run_id} | Delete run
[**delete_run_by_id**](RunsApi.md#delete_run_by_id) | **DELETE** /api/v1/runs/{id} | Delete run by id
[**get_run_by_id**](RunsApi.md#get_run_by_id) | **GET** /api/v1/runs/{id} | Get run by id
[**get_run_item**](RunsApi.md#get_run_item) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id} | Get run item
[**get_run_projects_runs**](RunsApi.md#get_run_projects_runs) | **GET** /api/v1/projects/{project_id}/runs/{run_id} | Get run
[**ingest_results**](RunsApi.md#ingest_results) | **POST** /api/v1/projects/{project_id}/runs/{run_id}/results | Ingest results
[**list_results**](RunsApi.md#list_results) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/results | List results
[**list_results_by_id**](RunsApi.md#list_results_by_id) | **GET** /api/v1/runs/{id}/results | List results by id
[**list_run_item_results**](RunsApi.md#list_run_item_results) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}/results | List run item results
[**list_run_items**](RunsApi.md#list_run_items) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/items | List run items
[**list_run_results_history_endpoint**](RunsApi.md#list_run_results_history_endpoint) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/results/history | List run results history endpoint
[**list_runs_projects_runs**](RunsApi.md#list_runs_projects_runs) | **GET** /api/v1/projects/{project_id}/runs | List runs
[**trigger_run**](RunsApi.md#trigger_run) | **POST** /api/v1/projects/{project_id}/runs/{run_id}/trigger | Trigger run
[**update_run**](RunsApi.md#update_run) | **PUT** /api/v1/projects/{project_id}/runs/{run_id} | Update run
[**update_run_by_id**](RunsApi.md#update_run_by_id) | **PUT** /api/v1/runs/{id} | Update run by id
[**update_run_item**](RunsApi.md#update_run_item) | **PUT** /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id} | Update run item


# **abandon_run**
> TestRun abandon_run(project_id, run_id, abandon_run_request)

Abandon run

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.abandon_run_request import AbandonRunRequest
from vulyk_client.models.test_run import TestRun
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
    api_instance = vulyk_client.RunsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug
    abandon_run_request = vulyk_client.AbandonRunRequest() # AbandonRunRequest | 

    try:
        # Abandon run
        api_response = api_instance.abandon_run(project_id, run_id, abandon_run_request)
        print("The response of RunsApi->abandon_run:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->abandon_run: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 
 **abandon_run_request** | [**AbandonRunRequest**](AbandonRunRequest.md)|  | 

### Return type

[**TestRun**](TestRun.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Run marked cancelled |  -  |
**400** | Bad request (RFC 9457 problem+json) |  -  |
**403** | Forbidden (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **create_result**
> TestResultDetail create_result(project_id, run_id, create_result)

Create result

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.create_result import CreateResult
from vulyk_client.models.test_result_detail import TestResultDetail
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
    api_instance = vulyk_client.RunsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug
    create_result = vulyk_client.CreateResult() # CreateResult | 

    try:
        # Create result
        api_response = api_instance.create_result(project_id, run_id, create_result)
        print("The response of RunsApi->create_result:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->create_result: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 
 **create_result** | [**CreateResult**](CreateResult.md)|  | 

### Return type

[**TestResultDetail**](TestResultDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Manual execution result |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **create_run**
> TestRunDetail create_run(project_id, create_run)

Create run

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.create_run import CreateRun
from vulyk_client.models.test_run_detail import TestRunDetail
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
    api_instance = vulyk_client.RunsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    create_run = vulyk_client.CreateRun() # CreateRun | 

    try:
        # Create run
        api_response = api_instance.create_run(project_id, create_run)
        print("The response of RunsApi->create_run:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->create_run: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **create_run** | [**CreateRun**](CreateRun.md)|  | 

### Return type

[**TestRunDetail**](TestRunDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Created run |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **delete_run**
> delete_run(project_id, run_id)

Delete run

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
    api_instance = vulyk_client.RunsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug

    try:
        # Delete run
        api_instance.delete_run(project_id, run_id)
    except Exception as e:
        print("Exception when calling RunsApi->delete_run: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 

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

# **delete_run_by_id**
> delete_run_by_id(id)

Delete run by id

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
    api_instance = vulyk_client.RunsApi(api_client)
    id = 'id_example' # str | Run UUID, display_id, or slug

    try:
        # Delete run by id
        api_instance.delete_run_by_id(id)
    except Exception as e:
        print("Exception when calling RunsApi->delete_run_by_id: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **str**| Run UUID, display_id, or slug | 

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

# **get_run_by_id**
> TestRun get_run_by_id(id)

Get run by id

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.test_run import TestRun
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
    api_instance = vulyk_client.RunsApi(api_client)
    id = 'id_example' # str | Run UUID, display_id, or slug

    try:
        # Get run by id
        api_response = api_instance.get_run_by_id(id)
        print("The response of RunsApi->get_run_by_id:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->get_run_by_id: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **str**| Run UUID, display_id, or slug | 

### Return type

[**TestRun**](TestRun.md)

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

# **get_run_item**
> RunItemExecution get_run_item(project_id, run_id, item_id)

Get run item

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.run_item_execution import RunItemExecution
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
    api_instance = vulyk_client.RunsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug
    item_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # Get run item
        api_response = api_instance.get_run_item(project_id, run_id, item_id)
        print("The response of RunsApi->get_run_item:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->get_run_item: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 
 **item_id** | **UUID**|  | 

### Return type

[**RunItemExecution**](RunItemExecution.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Execution view |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_run_projects_runs**
> TestRunDetail get_run_projects_runs(project_id, run_id)

Get run

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.test_run_detail import TestRunDetail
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
    api_instance = vulyk_client.RunsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug

    try:
        # Get run
        api_response = api_instance.get_run_projects_runs(project_id, run_id)
        print("The response of RunsApi->get_run_projects_runs:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->get_run_projects_runs: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 

### Return type

[**TestRunDetail**](TestRunDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Run detail |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **ingest_results**
> List[TestResult] ingest_results(project_id, run_id, bulk_ingest_results)

Ingest results

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.bulk_ingest_results import BulkIngestResults
from vulyk_client.models.test_result import TestResult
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
    api_instance = vulyk_client.RunsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug
    bulk_ingest_results = vulyk_client.BulkIngestResults() # BulkIngestResults | 

    try:
        # Ingest results
        api_response = api_instance.ingest_results(project_id, run_id, bulk_ingest_results)
        print("The response of RunsApi->ingest_results:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->ingest_results: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 
 **bulk_ingest_results** | [**BulkIngestResults**](BulkIngestResults.md)|  | 

### Return type

[**List[TestResult]**](TestResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Ingested results |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_results**
> PageTestResult list_results(project_id, run_id, limit=limit, offset=offset, configuration_id=configuration_id)

List results

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.page_test_result import PageTestResult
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
    api_instance = vulyk_client.RunsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug
    limit = 56 # int | Page size (default 50, max 500) (optional)
    offset = 56 # int |  (optional)
    configuration_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Filter by run matrix cell (optional)

    try:
        # List results
        api_response = api_instance.list_results(project_id, run_id, limit=limit, offset=offset, configuration_id=configuration_id)
        print("The response of RunsApi->list_results:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->list_results: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 
 **limit** | **int**| Page size (default 50, max 500) | [optional] 
 **offset** | **int**|  | [optional] 
 **configuration_id** | **UUID**| Filter by run matrix cell | [optional] 

### Return type

[**PageTestResult**](PageTestResult.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Results |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_results_by_id**
> PageTestResult list_results_by_id(id, limit=limit, offset=offset)

List results by id

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.page_test_result import PageTestResult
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
    api_instance = vulyk_client.RunsApi(api_client)
    id = 'id_example' # str | Run UUID, display_id, or slug
    limit = 56 # int | Page size (default 50, max 500) (optional)
    offset = 56 # int |  (optional)

    try:
        # List results by id
        api_response = api_instance.list_results_by_id(id, limit=limit, offset=offset)
        print("The response of RunsApi->list_results_by_id:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->list_results_by_id: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **str**| Run UUID, display_id, or slug | 
 **limit** | **int**| Page size (default 50, max 500) | [optional] 
 **offset** | **int**|  | [optional] 

### Return type

[**PageTestResult**](PageTestResult.md)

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

# **list_run_item_results**
> List[TestResultHistoryItem] list_run_item_results(project_id, run_id, item_id)

List run item results

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.test_result_history_item import TestResultHistoryItem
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
    api_instance = vulyk_client.RunsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug
    item_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # List run item results
        api_response = api_instance.list_run_item_results(project_id, run_id, item_id)
        print("The response of RunsApi->list_run_item_results:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->list_run_item_results: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 
 **item_id** | **UUID**|  | 

### Return type

[**List[TestResultHistoryItem]**](TestResultHistoryItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Per-case result history timeline |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_run_items**
> PageRunItemView list_run_items(project_id, run_id, limit=limit, offset=offset)

List run items

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.page_run_item_view import PageRunItemView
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
    api_instance = vulyk_client.RunsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug
    limit = 56 # int | Page size (default 50, max 500) (optional)
    offset = 56 # int |  (optional)

    try:
        # List run items
        api_response = api_instance.list_run_items(project_id, run_id, limit=limit, offset=offset)
        print("The response of RunsApi->list_run_items:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->list_run_items: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 
 **limit** | **int**| Page size (default 50, max 500) | [optional] 
 **offset** | **int**|  | [optional] 

### Return type

[**PageRunItemView**](PageRunItemView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Run items |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_run_results_history_endpoint**
> List[TestResultHistoryItem] list_run_results_history_endpoint(project_id, run_id, case_id=case_id)

List run results history endpoint

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.test_result_history_item import TestResultHistoryItem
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
    api_instance = vulyk_client.RunsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID |  (optional)

    try:
        # List run results history endpoint
        api_response = api_instance.list_run_results_history_endpoint(project_id, run_id, case_id=case_id)
        print("The response of RunsApi->list_run_results_history_endpoint:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->list_run_results_history_endpoint: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 
 **case_id** | **UUID**|  | [optional] 

### Return type

[**List[TestResultHistoryItem]**](TestResultHistoryItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Run-level result history |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_runs_projects_runs**
> PageTestRun list_runs_projects_runs(project_id, status=status, limit=limit, offset=offset)

List runs

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.page_test_run import PageTestRun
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
    api_instance = vulyk_client.RunsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    status = 'status_example' # str |  (optional)
    limit = 56 # int |  (optional)
    offset = 56 # int |  (optional)

    try:
        # List runs
        api_response = api_instance.list_runs_projects_runs(project_id, status=status, limit=limit, offset=offset)
        print("The response of RunsApi->list_runs_projects_runs:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->list_runs_projects_runs: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **status** | **str**|  | [optional] 
 **limit** | **int**|  | [optional] 
 **offset** | **int**|  | [optional] 

### Return type

[**PageTestRun**](PageTestRun.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Runs |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **trigger_run**
> TestRun trigger_run(project_id, run_id)

Trigger run

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.test_run import TestRun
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
    api_instance = vulyk_client.RunsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug

    try:
        # Trigger run
        api_response = api_instance.trigger_run(project_id, run_id)
        print("The response of RunsApi->trigger_run:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->trigger_run: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 

### Return type

[**TestRun**](TestRun.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Triggered |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **update_run**
> TestRunDetail update_run(project_id, run_id, update_run)

Update run

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.test_run_detail import TestRunDetail
from vulyk_client.models.update_run import UpdateRun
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
    api_instance = vulyk_client.RunsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug
    update_run = vulyk_client.UpdateRun() # UpdateRun | 

    try:
        # Update run
        api_response = api_instance.update_run(project_id, run_id, update_run)
        print("The response of RunsApi->update_run:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->update_run: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 
 **update_run** | [**UpdateRun**](UpdateRun.md)|  | 

### Return type

[**TestRunDetail**](TestRunDetail.md)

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

# **update_run_by_id**
> TestRun update_run_by_id(id, update_run)

Update run by id

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.test_run import TestRun
from vulyk_client.models.update_run import UpdateRun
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
    api_instance = vulyk_client.RunsApi(api_client)
    id = 'id_example' # str | Run UUID, display_id, or slug
    update_run = vulyk_client.UpdateRun() # UpdateRun | 

    try:
        # Update run by id
        api_response = api_instance.update_run_by_id(id, update_run)
        print("The response of RunsApi->update_run_by_id:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->update_run_by_id: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **str**| Run UUID, display_id, or slug | 
 **update_run** | [**UpdateRun**](UpdateRun.md)|  | 

### Return type

[**TestRun**](TestRun.md)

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

# **update_run_item**
> RunItemView update_run_item(project_id, run_id, item_id, update_run_item)

Update run item

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.run_item_view import RunItemView
from vulyk_client.models.update_run_item import UpdateRunItem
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
    api_instance = vulyk_client.RunsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug
    item_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    update_run_item = vulyk_client.UpdateRunItem() # UpdateRunItem | 

    try:
        # Update run item
        api_response = api_instance.update_run_item(project_id, run_id, item_id, update_run_item)
        print("The response of RunsApi->update_run_item:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling RunsApi->update_run_item: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 
 **item_id** | **UUID**|  | 
 **update_run_item** | [**UpdateRunItem**](UpdateRunItem.md)|  | 

### Return type

[**RunItemView**](RunItemView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated item |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

