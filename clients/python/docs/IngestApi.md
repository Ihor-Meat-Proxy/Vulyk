# vulyk_client.IngestApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**bulk_results**](IngestApi.md#bulk_results) | **POST** /api/v1/runs/{id}/results:bulk | Bulk results
[**ingest**](IngestApi.md#ingest) | **POST** /api/v1/runs/{id}/ingest | Ingest
[**pipeline_ingest**](IngestApi.md#pipeline_ingest) | **POST** /api/v1/projects/{project_id}/ingest | Pipeline ingest


# **bulk_results**
> BulkResultsResponse bulk_results(id, bulk_results_request)

Bulk results

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.bulk_results_request import BulkResultsRequest
from vulyk_client.models.bulk_results_response import BulkResultsResponse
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
    api_instance = vulyk_client.IngestApi(api_client)
    id = 'id_example' # str | Run UUID, display_id, or slug
    bulk_results_request = vulyk_client.BulkResultsRequest() # BulkResultsRequest | 

    try:
        # Bulk results
        api_response = api_instance.bulk_results(id, bulk_results_request)
        print("The response of IngestApi->bulk_results:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling IngestApi->bulk_results: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **str**| Run UUID, display_id, or slug | 
 **bulk_results_request** | [**BulkResultsRequest**](BulkResultsRequest.md)|  | 

### Return type

[**BulkResultsResponse**](BulkResultsResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Bulk insert summary |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **ingest**
> IngestResponse ingest(id, ingest_request)

Ingest

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.ingest_request import IngestRequest
from vulyk_client.models.ingest_response import IngestResponse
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
    api_instance = vulyk_client.IngestApi(api_client)
    id = 'id_example' # str | Run UUID, display_id, or slug
    ingest_request = vulyk_client.IngestRequest() # IngestRequest | 

    try:
        # Ingest
        api_response = api_instance.ingest(id, ingest_request)
        print("The response of IngestApi->ingest:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling IngestApi->ingest: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **str**| Run UUID, display_id, or slug | 
 **ingest_request** | [**IngestRequest**](IngestRequest.md)|  | 

### Return type

[**IngestResponse**](IngestResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Ingest summary |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **pipeline_ingest**
> PipelineIngestResponse pipeline_ingest(project_id, pipeline_ingest_request)

Pipeline ingest

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.pipeline_ingest_request import PipelineIngestRequest
from vulyk_client.models.pipeline_ingest_response import PipelineIngestResponse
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
    api_instance = vulyk_client.IngestApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    pipeline_ingest_request = vulyk_client.PipelineIngestRequest() # PipelineIngestRequest | 

    try:
        # Pipeline ingest
        api_response = api_instance.pipeline_ingest(project_id, pipeline_ingest_request)
        print("The response of IngestApi->pipeline_ingest:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling IngestApi->pipeline_ingest: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **pipeline_ingest_request** | [**PipelineIngestRequest**](PipelineIngestRequest.md)|  | 

### Return type

[**PipelineIngestResponse**](PipelineIngestResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Pipeline ingest |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

