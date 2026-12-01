# vulyk_client.CiReportApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**close_ci_run**](CiReportApi.md#close_ci_run) | **POST** /api/v1/projects/{project_id}/ci/runs/{run_id}/close | Close ci run
[**create_ci_token**](CiReportApi.md#create_ci_token) | **POST** /api/v1/projects/{project_id}/ci-tokens | Create ci token
[**get_ci_run**](CiReportApi.md#get_ci_run) | **GET** /api/v1/projects/{project_id}/ci/runs/{run_id} | Get ci run
[**ingest_ci_run**](CiReportApi.md#ingest_ci_run) | **POST** /api/v1/projects/{project_id}/ci/runs/{run_id}/ingest | Ingest ci run
[**list_ci_tokens**](CiReportApi.md#list_ci_tokens) | **GET** /api/v1/projects/{project_id}/ci-tokens | List ci tokens
[**open_ci_run**](CiReportApi.md#open_ci_run) | **POST** /api/v1/projects/{project_id}/ci/runs | Open ci run
[**post_ci_results**](CiReportApi.md#post_ci_results) | **POST** /api/v1/projects/{project_id}/ci/runs/{run_id}/results | Post ci results
[**revoke_ci_token**](CiReportApi.md#revoke_ci_token) | **DELETE** /api/v1/projects/{project_id}/ci-tokens/{token_id} | Revoke ci token
[**start_ci_run**](CiReportApi.md#start_ci_run) | **POST** /api/v1/projects/{project_id}/ci/runs/{run_id}/start | Start ci run


# **close_ci_run**
> TestRun close_ci_run(project_id, run_id, close_ci_run_request)

Close ci run

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.close_ci_run_request import CloseCiRunRequest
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
    api_instance = vulyk_client.CiReportApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug
    close_ci_run_request = vulyk_client.CloseCiRunRequest() # CloseCiRunRequest | 

    try:
        # Close ci run
        api_response = api_instance.close_ci_run(project_id, run_id, close_ci_run_request)
        print("The response of CiReportApi->close_ci_run:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CiReportApi->close_ci_run: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 
 **close_ci_run_request** | [**CloseCiRunRequest**](CloseCiRunRequest.md)|  | 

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

# **create_ci_token**
> CreateProjectCiTokenResponse create_ci_token(project_id, create_project_ci_token)

Create ci token

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.create_project_ci_token import CreateProjectCiToken
from vulyk_client.models.create_project_ci_token_response import CreateProjectCiTokenResponse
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
    api_instance = vulyk_client.CiReportApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    create_project_ci_token = vulyk_client.CreateProjectCiToken() # CreateProjectCiToken | 

    try:
        # Create ci token
        api_response = api_instance.create_ci_token(project_id, create_project_ci_token)
        print("The response of CiReportApi->create_ci_token:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CiReportApi->create_ci_token: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **create_project_ci_token** | [**CreateProjectCiToken**](CreateProjectCiToken.md)|  | 

### Return type

[**CreateProjectCiTokenResponse**](CreateProjectCiTokenResponse.md)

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

# **get_ci_run**
> TestRun get_ci_run(project_id, run_id)

Get ci run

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
    api_instance = vulyk_client.CiReportApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug

    try:
        # Get ci run
        api_response = api_instance.get_ci_run(project_id, run_id)
        print("The response of CiReportApi->get_ci_run:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CiReportApi->get_ci_run: %s\n" % e)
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
**200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **ingest_ci_run**
> CiRunResultsResponse ingest_ci_run(project_id, run_id, ingest_request)

Ingest ci run

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.ci_run_results_response import CiRunResultsResponse
from vulyk_client.models.ingest_request import IngestRequest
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
    api_instance = vulyk_client.CiReportApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug
    ingest_request = vulyk_client.IngestRequest() # IngestRequest | 

    try:
        # Ingest ci run
        api_response = api_instance.ingest_ci_run(project_id, run_id, ingest_request)
        print("The response of CiReportApi->ingest_ci_run:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CiReportApi->ingest_ci_run: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 
 **ingest_request** | [**IngestRequest**](IngestRequest.md)|  | 

### Return type

[**CiRunResultsResponse**](CiRunResultsResponse.md)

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

# **list_ci_tokens**
> List[ProjectCiTokenPublic] list_ci_tokens(project_id)

List ci tokens

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.project_ci_token_public import ProjectCiTokenPublic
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
    api_instance = vulyk_client.CiReportApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # List ci tokens
        api_response = api_instance.list_ci_tokens(project_id)
        print("The response of CiReportApi->list_ci_tokens:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CiReportApi->list_ci_tokens: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 

### Return type

[**List[ProjectCiTokenPublic]**](ProjectCiTokenPublic.md)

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

# **open_ci_run**
> OpenCiRunResponse open_ci_run(project_id, open_ci_run_request)

Open ci run

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.open_ci_run_request import OpenCiRunRequest
from vulyk_client.models.open_ci_run_response import OpenCiRunResponse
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
    api_instance = vulyk_client.CiReportApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    open_ci_run_request = vulyk_client.OpenCiRunRequest() # OpenCiRunRequest | 

    try:
        # Open ci run
        api_response = api_instance.open_ci_run(project_id, open_ci_run_request)
        print("The response of CiReportApi->open_ci_run:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CiReportApi->open_ci_run: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **open_ci_run_request** | [**OpenCiRunRequest**](OpenCiRunRequest.md)|  | 

### Return type

[**OpenCiRunResponse**](OpenCiRunResponse.md)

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

# **post_ci_results**
> CiRunResultsResponse post_ci_results(project_id, run_id, bulk_results_request)

Post ci results

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.bulk_results_request import BulkResultsRequest
from vulyk_client.models.ci_run_results_response import CiRunResultsResponse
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
    api_instance = vulyk_client.CiReportApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug
    bulk_results_request = vulyk_client.BulkResultsRequest() # BulkResultsRequest | 

    try:
        # Post ci results
        api_response = api_instance.post_ci_results(project_id, run_id, bulk_results_request)
        print("The response of CiReportApi->post_ci_results:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CiReportApi->post_ci_results: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 
 **bulk_results_request** | [**BulkResultsRequest**](BulkResultsRequest.md)|  | 

### Return type

[**CiRunResultsResponse**](CiRunResultsResponse.md)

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

# **revoke_ci_token**
> revoke_ci_token(project_id, token_id)

Revoke ci token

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
    api_instance = vulyk_client.CiReportApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    token_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # Revoke ci token
        api_instance.revoke_ci_token(project_id, token_id)
    except Exception as e:
        print("Exception when calling CiReportApi->revoke_ci_token: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **token_id** | **UUID**|  | 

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
**204** | Revoked |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **start_ci_run**
> TestRun start_ci_run(project_id, run_id, start_ci_run_request)

Start ci run

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.start_ci_run_request import StartCiRunRequest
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
    api_instance = vulyk_client.CiReportApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug
    start_ci_run_request = vulyk_client.StartCiRunRequest() # StartCiRunRequest | 

    try:
        # Start ci run
        api_response = api_instance.start_ci_run(project_id, run_id, start_ci_run_request)
        print("The response of CiReportApi->start_ci_run:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CiReportApi->start_ci_run: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 
 **start_ci_run_request** | [**StartCiRunRequest**](StartCiRunRequest.md)|  | 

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

