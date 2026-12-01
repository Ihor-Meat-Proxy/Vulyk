# vulyk_client.ExecutionsApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**case_executions**](ExecutionsApi.md#case_executions) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/executions | Case executions
[**create_campaign**](ExecutionsApi.md#create_campaign) | **POST** /api/v1/projects/{project_id}/campaigns | Create campaign
[**create_iteration**](ExecutionsApi.md#create_iteration) | **POST** /api/v1/projects/{project_id}/campaigns/{campaign_id}/iterations | Create iteration
[**create_iteration_top**](ExecutionsApi.md#create_iteration_top) | **POST** /api/v1/projects/{project_id}/iterations | Create iteration top
[**delete_campaign**](ExecutionsApi.md#delete_campaign) | **DELETE** /api/v1/projects/{project_id}/campaigns/{campaign_id} | Delete campaign
[**delete_iteration**](ExecutionsApi.md#delete_iteration) | **DELETE** /api/v1/projects/{project_id}/iterations/{iteration_id} | Delete iteration
[**delete_suite_run**](ExecutionsApi.md#delete_suite_run) | **DELETE** /api/v1/projects/{project_id}/suites-runs/{run_id} | Delete suite run
[**executions_tree**](ExecutionsApi.md#executions_tree) | **GET** /api/v1/projects/{project_id}/executions/tree | Executions tree
[**get_campaign**](ExecutionsApi.md#get_campaign) | **GET** /api/v1/projects/{project_id}/campaigns/{campaign_id} | Get campaign
[**get_iteration**](ExecutionsApi.md#get_iteration) | **GET** /api/v1/projects/{project_id}/iterations/{iteration_id} | Get iteration
[**iteration_dashboard**](ExecutionsApi.md#iteration_dashboard) | **GET** /api/v1/projects/{project_id}/iterations/{iteration_id}/dashboard | Iteration dashboard
[**list_campaign_iterations**](ExecutionsApi.md#list_campaign_iterations) | **GET** /api/v1/projects/{project_id}/campaigns/{campaign_id}/iterations | List campaign iterations
[**list_campaigns**](ExecutionsApi.md#list_campaigns) | **GET** /api/v1/projects/{project_id}/campaigns | List campaigns
[**list_iteration_items**](ExecutionsApi.md#list_iteration_items) | **GET** /api/v1/projects/{project_id}/iterations/{iteration_id}/items | List iteration items
[**list_iterations**](ExecutionsApi.md#list_iterations) | **GET** /api/v1/projects/{project_id}/iterations | List iterations
[**list_suite_results**](ExecutionsApi.md#list_suite_results) | **GET** /api/v1/projects/{project_id}/suites-runs/{run_id}/results | List suite results
[**list_suites_projects_iterations_suites**](ExecutionsApi.md#list_suites_projects_iterations_suites) | **GET** /api/v1/projects/{project_id}/iterations/{iteration_id}/suites | List suites
[**rerun_suite**](ExecutionsApi.md#rerun_suite) | **POST** /api/v1/projects/{project_id}/suites-runs/{run_id} | Rerun suite
[**update_campaign**](ExecutionsApi.md#update_campaign) | **PUT** /api/v1/projects/{project_id}/campaigns/{campaign_id} | Update campaign
[**update_iteration**](ExecutionsApi.md#update_iteration) | **PUT** /api/v1/projects/{project_id}/iterations/{iteration_id} | Update iteration


# **case_executions**
> CaseExecutionHistoryPage case_executions(project_id, case_id, limit=limit, offset=offset)

Case executions

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.case_execution_history_page import CaseExecutionHistoryPage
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    limit = 56 # int | Page size (default 25, max 200) (optional)
    offset = 56 # int | Offset (default 0) (optional)

    try:
        # Case executions
        api_response = api_instance.case_executions(project_id, case_id, limit=limit, offset=offset)
        print("The response of ExecutionsApi->case_executions:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->case_executions: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **case_id** | **UUID**|  | 
 **limit** | **int**| Page size (default 25, max 200) | [optional] 
 **offset** | **int**| Offset (default 0) | [optional] 

### Return type

[**CaseExecutionHistoryPage**](CaseExecutionHistoryPage.md)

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

# **create_campaign**
> Campaign create_campaign(project_id, create_campaign)

Create campaign

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.campaign import Campaign
from vulyk_client.models.create_campaign import CreateCampaign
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    create_campaign = vulyk_client.CreateCampaign() # CreateCampaign | 

    try:
        # Create campaign
        api_response = api_instance.create_campaign(project_id, create_campaign)
        print("The response of ExecutionsApi->create_campaign:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->create_campaign: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **create_campaign** | [**CreateCampaign**](CreateCampaign.md)|  | 

### Return type

[**Campaign**](Campaign.md)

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

# **create_iteration**
> Iteration create_iteration(project_id, campaign_id, create_iteration)

Create iteration

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.create_iteration import CreateIteration
from vulyk_client.models.iteration import Iteration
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    campaign_id = 'campaign_id_example' # str | Campaign UUID or display_id
    create_iteration = vulyk_client.CreateIteration() # CreateIteration | 

    try:
        # Create iteration
        api_response = api_instance.create_iteration(project_id, campaign_id, create_iteration)
        print("The response of ExecutionsApi->create_iteration:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->create_iteration: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **campaign_id** | **str**| Campaign UUID or display_id | 
 **create_iteration** | [**CreateIteration**](CreateIteration.md)|  | 

### Return type

[**Iteration**](Iteration.md)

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

# **create_iteration_top**
> Iteration create_iteration_top(project_id, create_iteration)

Create iteration top

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.create_iteration import CreateIteration
from vulyk_client.models.iteration import Iteration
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    create_iteration = vulyk_client.CreateIteration() # CreateIteration | 

    try:
        # Create iteration top
        api_response = api_instance.create_iteration_top(project_id, create_iteration)
        print("The response of ExecutionsApi->create_iteration_top:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->create_iteration_top: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **create_iteration** | [**CreateIteration**](CreateIteration.md)|  | 

### Return type

[**Iteration**](Iteration.md)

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

# **delete_campaign**
> delete_campaign(project_id, campaign_id)

Delete campaign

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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    campaign_id = 'campaign_id_example' # str | Campaign UUID or display_id

    try:
        # Delete campaign
        api_instance.delete_campaign(project_id, campaign_id)
    except Exception as e:
        print("Exception when calling ExecutionsApi->delete_campaign: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **campaign_id** | **str**| Campaign UUID or display_id | 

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

# **delete_iteration**
> delete_iteration(project_id, iteration_id)

Delete iteration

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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    iteration_id = 'iteration_id_example' # str | Iteration UUID or display_id

    try:
        # Delete iteration
        api_instance.delete_iteration(project_id, iteration_id)
    except Exception as e:
        print("Exception when calling ExecutionsApi->delete_iteration: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **iteration_id** | **str**| Iteration UUID or display_id | 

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

# **delete_suite_run**
> delete_suite_run(project_id, run_id)

Delete suite run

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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug

    try:
        # Delete suite run
        api_instance.delete_suite_run(project_id, run_id)
    except Exception as e:
        print("Exception when calling ExecutionsApi->delete_suite_run: %s\n" % e)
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

# **executions_tree**
> List[ExecutionsTreeNode] executions_tree(project_id)

Executions tree

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.executions_tree_node import ExecutionsTreeNode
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # Executions tree
        api_response = api_instance.executions_tree(project_id)
        print("The response of ExecutionsApi->executions_tree:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->executions_tree: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 

### Return type

[**List[ExecutionsTreeNode]**](ExecutionsTreeNode.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Campaign/iteration tree |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_campaign**
> Campaign get_campaign(project_id, campaign_id)

Get campaign

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.campaign import Campaign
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    campaign_id = 'campaign_id_example' # str | Campaign UUID or display_id

    try:
        # Get campaign
        api_response = api_instance.get_campaign(project_id, campaign_id)
        print("The response of ExecutionsApi->get_campaign:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->get_campaign: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **campaign_id** | **str**| Campaign UUID or display_id | 

### Return type

[**Campaign**](Campaign.md)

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

# **get_iteration**
> Iteration get_iteration(project_id, iteration_id)

Get iteration

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.iteration import Iteration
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    iteration_id = 'iteration_id_example' # str | Iteration UUID or display_id

    try:
        # Get iteration
        api_response = api_instance.get_iteration(project_id, iteration_id)
        print("The response of ExecutionsApi->get_iteration:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->get_iteration: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **iteration_id** | **str**| Iteration UUID or display_id | 

### Return type

[**Iteration**](Iteration.md)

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

# **iteration_dashboard**
> IterationDashboard iteration_dashboard(project_id, iteration_id)

Iteration dashboard

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.iteration_dashboard import IterationDashboard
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    iteration_id = 'iteration_id_example' # str | Iteration UUID or display_id

    try:
        # Iteration dashboard
        api_response = api_instance.iteration_dashboard(project_id, iteration_id)
        print("The response of ExecutionsApi->iteration_dashboard:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->iteration_dashboard: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **iteration_id** | **str**| Iteration UUID or display_id | 

### Return type

[**IterationDashboard**](IterationDashboard.md)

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

# **list_campaign_iterations**
> List[Iteration] list_campaign_iterations(project_id, campaign_id)

List campaign iterations

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.iteration import Iteration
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    campaign_id = 'campaign_id_example' # str | Campaign UUID or display_id

    try:
        # List campaign iterations
        api_response = api_instance.list_campaign_iterations(project_id, campaign_id)
        print("The response of ExecutionsApi->list_campaign_iterations:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->list_campaign_iterations: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **campaign_id** | **str**| Campaign UUID or display_id | 

### Return type

[**List[Iteration]**](Iteration.md)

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

# **list_campaigns**
> List[Campaign] list_campaigns(project_id)

List campaigns

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.campaign import Campaign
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # List campaigns
        api_response = api_instance.list_campaigns(project_id)
        print("The response of ExecutionsApi->list_campaigns:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->list_campaigns: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 

### Return type

[**List[Campaign]**](Campaign.md)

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

# **list_iteration_items**
> List[IterationItemView] list_iteration_items(project_id, iteration_id)

List iteration items

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.iteration_item_view import IterationItemView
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    iteration_id = 'iteration_id_example' # str | Iteration UUID or display_id

    try:
        # List iteration items
        api_response = api_instance.list_iteration_items(project_id, iteration_id)
        print("The response of ExecutionsApi->list_iteration_items:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->list_iteration_items: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **iteration_id** | **str**| Iteration UUID or display_id | 

### Return type

[**List[IterationItemView]**](IterationItemView.md)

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

# **list_iterations**
> List[Iteration] list_iterations(project_id)

List iterations

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.iteration import Iteration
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # List iterations
        api_response = api_instance.list_iterations(project_id)
        print("The response of ExecutionsApi->list_iterations:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->list_iterations: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 

### Return type

[**List[Iteration]**](Iteration.md)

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

# **list_suite_results**
> PageSuiteResultRow list_suite_results(project_id, run_id, limit=limit, offset=offset)

List suite results

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.page_suite_result_row import PageSuiteResultRow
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug
    limit = 56 # int | Page size (default 25, max 200) (optional)
    offset = 56 # int | Offset (default 0) (optional)

    try:
        # List suite results
        api_response = api_instance.list_suite_results(project_id, run_id, limit=limit, offset=offset)
        print("The response of ExecutionsApi->list_suite_results:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->list_suite_results: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 
 **limit** | **int**| Page size (default 25, max 200) | [optional] 
 **offset** | **int**| Offset (default 0) | [optional] 

### Return type

[**PageSuiteResultRow**](PageSuiteResultRow.md)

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

# **list_suites_projects_iterations_suites**
> PageAutomatedSuite list_suites_projects_iterations_suites(project_id, iteration_id, status=status, created_by=created_by, q=q, limit=limit, offset=offset, sort=sort)

List suites

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.page_automated_suite import PageAutomatedSuite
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    iteration_id = 'iteration_id_example' # str | Iteration UUID or display_id
    status = 'status_example' # str | Filter by suite status (optional)
    created_by = 'created_by_example' # str | Filter by creator (optional)
    q = 'q_example' # str | Search text (optional)
    limit = 56 # int | Page size (default 25, max 200) (optional)
    offset = 56 # int | Offset (default 0) (optional)
    sort = 'sort_example' # str | Sort key (default created_at_desc) (optional)

    try:
        # List suites
        api_response = api_instance.list_suites_projects_iterations_suites(project_id, iteration_id, status=status, created_by=created_by, q=q, limit=limit, offset=offset, sort=sort)
        print("The response of ExecutionsApi->list_suites_projects_iterations_suites:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->list_suites_projects_iterations_suites: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **iteration_id** | **str**| Iteration UUID or display_id | 
 **status** | **str**| Filter by suite status | [optional] 
 **created_by** | **str**| Filter by creator | [optional] 
 **q** | **str**| Search text | [optional] 
 **limit** | **int**| Page size (default 25, max 200) | [optional] 
 **offset** | **int**| Offset (default 0) | [optional] 
 **sort** | **str**| Sort key (default created_at_desc) | [optional] 

### Return type

[**PageAutomatedSuite**](PageAutomatedSuite.md)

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

# **rerun_suite**
> AutomatedSuite rerun_suite(project_id, run_id)

Rerun suite

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.automated_suite import AutomatedSuite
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = 'run_id_example' # str | Run UUID, display_id, or slug

    try:
        # Rerun suite
        api_response = api_instance.rerun_suite(project_id, run_id)
        print("The response of ExecutionsApi->rerun_suite:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->rerun_suite: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **run_id** | **str**| Run UUID, display_id, or slug | 

### Return type

[**AutomatedSuite**](AutomatedSuite.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Rerun stub / new suite shell |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **update_campaign**
> Campaign update_campaign(project_id, campaign_id, update_campaign)

Update campaign

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.campaign import Campaign
from vulyk_client.models.update_campaign import UpdateCampaign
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    campaign_id = 'campaign_id_example' # str | Campaign UUID or display_id
    update_campaign = vulyk_client.UpdateCampaign() # UpdateCampaign | 

    try:
        # Update campaign
        api_response = api_instance.update_campaign(project_id, campaign_id, update_campaign)
        print("The response of ExecutionsApi->update_campaign:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->update_campaign: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **campaign_id** | **str**| Campaign UUID or display_id | 
 **update_campaign** | [**UpdateCampaign**](UpdateCampaign.md)|  | 

### Return type

[**Campaign**](Campaign.md)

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

# **update_iteration**
> Iteration update_iteration(project_id, iteration_id, update_iteration)

Update iteration

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.iteration import Iteration
from vulyk_client.models.update_iteration import UpdateIteration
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
    api_instance = vulyk_client.ExecutionsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    iteration_id = 'iteration_id_example' # str | Iteration UUID or display_id
    update_iteration = vulyk_client.UpdateIteration() # UpdateIteration | 

    try:
        # Update iteration
        api_response = api_instance.update_iteration(project_id, iteration_id, update_iteration)
        print("The response of ExecutionsApi->update_iteration:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ExecutionsApi->update_iteration: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **iteration_id** | **str**| Iteration UUID or display_id | 
 **update_iteration** | [**UpdateIteration**](UpdateIteration.md)|  | 

### Return type

[**Iteration**](Iteration.md)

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

