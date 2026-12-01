# vulyk_client.JobsApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_job_jobs**](JobsApi.md#get_job_jobs) | **GET** /api/v1/jobs/{id} | Get job


# **get_job_jobs**
> Job get_job_jobs(id)

Get job

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.job import Job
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
    api_instance = vulyk_client.JobsApi(api_client)
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Job id

    try:
        # Get job
        api_response = api_instance.get_job_jobs(id)
        print("The response of JobsApi->get_job_jobs:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling JobsApi->get_job_jobs: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **UUID**| Job id | 

### Return type

[**Job**](Job.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Job |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

