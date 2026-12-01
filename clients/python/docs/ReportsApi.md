# vulyk_client.ReportsApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**coverage**](ReportsApi.md#coverage) | **GET** /api/v1/projects/{project_id}/reports/coverage | Coverage
[**coverage_detail**](ReportsApi.md#coverage_detail) | **GET** /api/v1/projects/{project_id}/reports/coverage/detail | Coverage detail
[**export_report**](ReportsApi.md#export_report) | **GET** /api/v1/projects/{project_id}/reports/export | Export report
[**flaky**](ReportsApi.md#flaky) | **GET** /api/v1/projects/{project_id}/reports/flaky | Flaky
[**project_dashboard**](ReportsApi.md#project_dashboard) | **GET** /api/v1/projects/{project_id}/reports/dashboard | Project dashboard
[**run_case_expand**](ReportsApi.md#run_case_expand) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id}/cases/{case_id} | Run case expand
[**run_case_results**](ReportsApi.md#run_case_results) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id}/results | Run case results
[**run_groups**](ReportsApi.md#run_groups) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id}/groups | Run groups
[**run_report_detail**](ReportsApi.md#run_report_detail) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id} | Run report detail
[**run_summary**](ReportsApi.md#run_summary) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id}/summary | Run summary
[**trends**](ReportsApi.md#trends) | **GET** /api/v1/projects/{project_id}/reports/trends | Trends


# **coverage**
> RequirementCoverageReport coverage(project_id)

Coverage

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.requirement_coverage_report import RequirementCoverageReport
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
    api_instance = vulyk_client.ReportsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id

    try:
        # Coverage
        api_response = api_instance.coverage(project_id)
        print("The response of ReportsApi->coverage:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ReportsApi->coverage: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 

### Return type

[**RequirementCoverageReport**](RequirementCoverageReport.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Requirement coverage |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **coverage_detail**
> RequirementCoverageDetail coverage_detail(project_id)

Coverage detail

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.requirement_coverage_detail import RequirementCoverageDetail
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
    api_instance = vulyk_client.ReportsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id

    try:
        # Coverage detail
        api_response = api_instance.coverage_detail(project_id)
        print("The response of ReportsApi->coverage_detail:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ReportsApi->coverage_detail: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 

### Return type

[**RequirementCoverageDetail**](RequirementCoverageDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Coverage drill-down with linked cases |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **export_report**
> export_report(project_id, format=format, report=report, run_id=run_id)

Export report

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
    api_instance = vulyk_client.ReportsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    format = 'format_example' # str | csv or pdf (optional)
    report = 'report_example' # str | dashboard|coverage|trends|flaky|run|run_results (optional)
    run_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Required when report=run or run_results (optional)

    try:
        # Export report
        api_instance.export_report(project_id, format=format, report=report, run_id=run_id)
    except Exception as e:
        print("Exception when calling ReportsApi->export_report: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **format** | **str**| csv or pdf | [optional] 
 **report** | **str**| dashboard|coverage|trends|flaky|run|run_results | [optional] 
 **run_id** | **UUID**| Required when report&#x3D;run or run_results | [optional] 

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
**200** | Exported report file |  -  |
**400** | Bad request (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **flaky**
> FlakyReport flaky(project_id, lookback_runs=lookback_runs, limit=limit)

Flaky

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.flaky_report import FlakyReport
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
    api_instance = vulyk_client.ReportsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    lookback_runs = 56 # int | Recent runs to inspect (optional)
    limit = 56 # int | Max flaky cases (optional)

    try:
        # Flaky
        api_response = api_instance.flaky(project_id, lookback_runs=lookback_runs, limit=limit)
        print("The response of ReportsApi->flaky:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ReportsApi->flaky: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **lookback_runs** | **int**| Recent runs to inspect | [optional] 
 **limit** | **int**| Max flaky cases | [optional] 

### Return type

[**FlakyReport**](FlakyReport.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Flaky cases |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **project_dashboard**
> ProjectDashboard project_dashboard(project_id)

Project dashboard

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.project_dashboard import ProjectDashboard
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
    api_instance = vulyk_client.ReportsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id

    try:
        # Project dashboard
        api_response = api_instance.project_dashboard(project_id)
        print("The response of ReportsApi->project_dashboard:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ReportsApi->project_dashboard: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 

### Return type

[**ProjectDashboard**](ProjectDashboard.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Per-project dashboard |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **run_case_expand**
> RunCaseResultExpand run_case_expand(project_id, run_id, case_id)

Run case expand

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.run_case_result_expand import RunCaseResultExpand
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
    api_instance = vulyk_client.ReportsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    run_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Run id
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Case id

    try:
        # Run case expand
        api_response = api_instance.run_case_expand(project_id, run_id, case_id)
        print("The response of ReportsApi->run_case_expand:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ReportsApi->run_case_expand: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **run_id** | **UUID**| Run id | 
 **case_id** | **UUID**| Case id | 

### Return type

[**RunCaseResultExpand**](RunCaseResultExpand.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Expanded steps and comment history |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **run_case_results**
> RunCaseResultsPage run_case_results(project_id, run_id, status=status, folder=folder, suite_id=suite_id, priority=priority, assignee=assignee, q=q, sort=sort, limit=limit, offset=offset)

Run case results

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.run_case_results_page import RunCaseResultsPage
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
    api_instance = vulyk_client.ReportsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    run_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Run id
    status = 'status_example' # str |  (optional)
    folder = 'folder_example' # str | Folder path prefix (e.g. `Auth / Login`) or exact match. (optional)
    suite_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID |  (optional)
    priority = 'priority_example' # str |  (optional)
    assignee = 'assignee_example' # str |  (optional)
    q = 'q_example' # str |  (optional)
    sort = 'sort_example' # str | `key`, `title`, `status`, `duration`, `folder`, `priority`, `assignee` with optional `_asc` / `_desc` suffix (default `key_asc`). (optional)
    limit = 56 # int |  (optional)
    offset = 56 # int |  (optional)

    try:
        # Run case results
        api_response = api_instance.run_case_results(project_id, run_id, status=status, folder=folder, suite_id=suite_id, priority=priority, assignee=assignee, q=q, sort=sort, limit=limit, offset=offset)
        print("The response of ReportsApi->run_case_results:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ReportsApi->run_case_results: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **run_id** | **UUID**| Run id | 
 **status** | **str**|  | [optional] 
 **folder** | **str**| Folder path prefix (e.g. &#x60;Auth / Login&#x60;) or exact match. | [optional] 
 **suite_id** | **UUID**|  | [optional] 
 **priority** | **str**|  | [optional] 
 **assignee** | **str**|  | [optional] 
 **q** | **str**|  | [optional] 
 **sort** | **str**| &#x60;key&#x60;, &#x60;title&#x60;, &#x60;status&#x60;, &#x60;duration&#x60;, &#x60;folder&#x60;, &#x60;priority&#x60;, &#x60;assignee&#x60; with optional &#x60;_asc&#x60; / &#x60;_desc&#x60; suffix (default &#x60;key_asc&#x60;). | [optional] 
 **limit** | **int**|  | [optional] 
 **offset** | **int**|  | [optional] 

### Return type

[**RunCaseResultsPage**](RunCaseResultsPage.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Paginated run case results |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **run_groups**
> RunResultGroups run_groups(project_id, run_id, group_by=group_by, status=status, folder=folder, suite_id=suite_id, priority=priority, assignee=assignee, q=q)

Run groups

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.run_result_groups import RunResultGroups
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
    api_instance = vulyk_client.ReportsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    run_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Run id
    group_by = 'group_by_example' # str | `folder` (default) or `status` (optional)
    status = 'status_example' # str |  (optional)
    folder = 'folder_example' # str |  (optional)
    suite_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID |  (optional)
    priority = 'priority_example' # str |  (optional)
    assignee = 'assignee_example' # str |  (optional)
    q = 'q_example' # str |  (optional)

    try:
        # Run groups
        api_response = api_instance.run_groups(project_id, run_id, group_by=group_by, status=status, folder=folder, suite_id=suite_id, priority=priority, assignee=assignee, q=q)
        print("The response of ReportsApi->run_groups:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ReportsApi->run_groups: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **run_id** | **UUID**| Run id | 
 **group_by** | **str**| &#x60;folder&#x60; (default) or &#x60;status&#x60; | [optional] 
 **status** | **str**|  | [optional] 
 **folder** | **str**|  | [optional] 
 **suite_id** | **UUID**|  | [optional] 
 **priority** | **str**|  | [optional] 
 **assignee** | **str**|  | [optional] 
 **q** | **str**|  | [optional] 

### Return type

[**RunResultGroups**](RunResultGroups.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Grouped run results |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **run_report_detail**
> RunReportDetail run_report_detail(project_id, run_id)

Run report detail

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.run_report_detail import RunReportDetail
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
    api_instance = vulyk_client.ReportsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    run_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Run id

    try:
        # Run report detail
        api_response = api_instance.run_report_detail(project_id, run_id)
        print("The response of ReportsApi->run_report_detail:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ReportsApi->run_report_detail: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **run_id** | **UUID**| Run id | 

### Return type

[**RunReportDetail**](RunReportDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Run report detail |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **run_summary**
> RunSummaryReport run_summary(project_id, run_id)

Run summary

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.run_summary_report import RunSummaryReport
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
    api_instance = vulyk_client.ReportsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    run_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Run id

    try:
        # Run summary
        api_response = api_instance.run_summary(project_id, run_id)
        print("The response of ReportsApi->run_summary:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ReportsApi->run_summary: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **run_id** | **UUID**| Run id | 

### Return type

[**RunSummaryReport**](RunSummaryReport.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Run summary |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **trends**
> PassFailTrends trends(project_id, granularity=granularity, limit=limit)

Trends

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.pass_fail_trends import PassFailTrends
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
    api_instance = vulyk_client.ReportsApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    granularity = 'granularity_example' # str | run or day (optional)
    limit = 56 # int | Max points (optional)

    try:
        # Trends
        api_response = api_instance.trends(project_id, granularity=granularity, limit=limit)
        print("The response of ReportsApi->trends:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling ReportsApi->trends: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **granularity** | **str**| run or day | [optional] 
 **limit** | **int**| Max points | [optional] 

### Return type

[**PassFailTrends**](PassFailTrends.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Pass/fail trends |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

