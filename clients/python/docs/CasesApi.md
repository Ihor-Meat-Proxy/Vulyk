# vulyk_client.CasesApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**bulk_cases**](CasesApi.md#bulk_cases) | **POST** /api/v1/projects/{project_id}/cases/bulk | Bulk cases
[**clone_case**](CasesApi.md#clone_case) | **POST** /api/v1/projects/{project_id}/cases/{case_id}/clone | Clone case
[**create_case**](CasesApi.md#create_case) | **POST** /api/v1/projects/{project_id}/cases | Create case
[**delete_case**](CasesApi.md#delete_case) | **DELETE** /api/v1/projects/{project_id}/cases/{case_id} | Delete case
[**export_case_pdf_by_id_or_key**](CasesApi.md#export_case_pdf_by_id_or_key) | **GET** /api/v1/cases/{id_or_key}/export.pdf | Export case pdf by id or key
[**export_case_pdf_project**](CasesApi.md#export_case_pdf_project) | **GET** /api/v1/projects/{project_id}/cases/{id_or_key}/export.pdf | Export case pdf project
[**export_cases_bulk_handler**](CasesApi.md#export_cases_bulk_handler) | **POST** /api/v1/projects/{project_id}/cases/export | Export cases bulk handler
[**get_case**](CasesApi.md#get_case) | **GET** /api/v1/projects/{project_id}/cases/{case_id} | Get case
[**get_case_by_key**](CasesApi.md#get_case_by_key) | **GET** /api/v1/cases/by-key/{key} | Get case by key
[**get_version**](CasesApi.md#get_version) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/versions/{version} | Get version
[**list_case_results_by_id**](CasesApi.md#list_case_results_by_id) | **GET** /api/v1/cases/{case_id}/results | List case results by id
[**list_case_results_project**](CasesApi.md#list_case_results_project) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/results | List case results project
[**list_cases**](CasesApi.md#list_cases) | **GET** /api/v1/projects/{project_id}/cases | List cases
[**list_similar_cases**](CasesApi.md#list_similar_cases) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/similar | List similar cases
[**list_versions**](CasesApi.md#list_versions) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/versions | List versions
[**search_cases**](CasesApi.md#search_cases) | **GET** /api/v1/projects/{project_id}/cases/search | Search cases
[**set_custom_fields**](CasesApi.md#set_custom_fields) | **POST** /api/v1/projects/{project_id}/cases/{case_id}/custom-fields | Set custom fields
[**update_case**](CasesApi.md#update_case) | **PUT** /api/v1/projects/{project_id}/cases/{case_id} | Update case


# **bulk_cases**
> BulkCasesResponse bulk_cases(project_id, bulk_cases_request)

Bulk cases

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.bulk_cases_request import BulkCasesRequest
from vulyk_client.models.bulk_cases_response import BulkCasesResponse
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
    api_instance = vulyk_client.CasesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    bulk_cases_request = vulyk_client.BulkCasesRequest() # BulkCasesRequest | 

    try:
        # Bulk cases
        api_response = api_instance.bulk_cases(project_id, bulk_cases_request)
        print("The response of CasesApi->bulk_cases:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CasesApi->bulk_cases: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **bulk_cases_request** | [**BulkCasesRequest**](BulkCasesRequest.md)|  | 

### Return type

[**BulkCasesResponse**](BulkCasesResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Bulk result |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **clone_case**
> TestCaseDetail clone_case(project_id, case_id, clone_case)

Clone case

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.clone_case import CloneCase
from vulyk_client.models.test_case_detail import TestCaseDetail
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
    api_instance = vulyk_client.CasesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Source case id
    clone_case = vulyk_client.CloneCase() # CloneCase | 

    try:
        # Clone case
        api_response = api_instance.clone_case(project_id, case_id, clone_case)
        print("The response of CasesApi->clone_case:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CasesApi->clone_case: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **case_id** | **UUID**| Source case id | 
 **clone_case** | [**CloneCase**](CloneCase.md)|  | 

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Cloned case |  -  |
**403** | Forbidden (RFC 9457 problem+json) |  -  |
**404** | Not found (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **create_case**
> TestCaseDetail create_case(project_id, create_case)

Create case

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.create_case import CreateCase
from vulyk_client.models.test_case_detail import TestCaseDetail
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
    api_instance = vulyk_client.CasesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    create_case = vulyk_client.CreateCase() # CreateCase | 

    try:
        # Create case
        api_response = api_instance.create_case(project_id, create_case)
        print("The response of CasesApi->create_case:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CasesApi->create_case: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **create_case** | [**CreateCase**](CreateCase.md)|  | 

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Created case |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **delete_case**
> delete_case(project_id, case_id)

Delete case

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
    api_instance = vulyk_client.CasesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Case id

    try:
        # Delete case
        api_instance.delete_case(project_id, case_id)
    except Exception as e:
        print("Exception when calling CasesApi->delete_case: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **case_id** | **UUID**| Case id | 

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

# **export_case_pdf_by_id_or_key**
> export_case_pdf_by_id_or_key(id_or_key, results=results, locale=locale)

Export case pdf by id or key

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
    api_instance = vulyk_client.CasesApi(api_client)
    id_or_key = 'id_or_key_example' # str | Case UUID or key
    results = 56 # int | Latest mixed results to include (default 5) (optional)
    locale = 'locale_example' # str | Label locale: en, uk, fr, es, de (optional)

    try:
        # Export case pdf by id or key
        api_instance.export_case_pdf_by_id_or_key(id_or_key, results=results, locale=locale)
    except Exception as e:
        print("Exception when calling CasesApi->export_case_pdf_by_id_or_key: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id_or_key** | **str**| Case UUID or key | 
 **results** | **int**| Latest mixed results to include (default 5) | [optional] 
 **locale** | **str**| Label locale: en, uk, fr, es, de | [optional] 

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
**200** | Case PDF export |  -  |
**404** | Not found (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **export_case_pdf_project**
> export_case_pdf_project(project_id, id_or_key, results=results, locale=locale)

Export case pdf project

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
    api_instance = vulyk_client.CasesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    id_or_key = 'id_or_key_example' # str | Case UUID or key (e.g. PLTK-2194)
    results = 56 # int | Latest mixed results to include (default 5, max 50) (optional)
    locale = 'locale_example' # str | Label locale: en, uk, fr, es, de (optional)

    try:
        # Export case pdf project
        api_instance.export_case_pdf_project(project_id, id_or_key, results=results, locale=locale)
    except Exception as e:
        print("Exception when calling CasesApi->export_case_pdf_project: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **id_or_key** | **str**| Case UUID or key (e.g. PLTK-2194) | 
 **results** | **int**| Latest mixed results to include (default 5, max 50) | [optional] 
 **locale** | **str**| Label locale: en, uk, fr, es, de | [optional] 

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
**200** | Case PDF export |  -  |
**404** | Not found (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **export_cases_bulk_handler**
> export_cases_bulk_handler(project_id, bulk_export_request)

Export cases bulk handler

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.bulk_export_request import BulkExportRequest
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
    api_instance = vulyk_client.CasesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    bulk_export_request = vulyk_client.BulkExportRequest() # BulkExportRequest | 

    try:
        # Export cases bulk handler
        api_instance.export_cases_bulk_handler(project_id, bulk_export_request)
    except Exception as e:
        print("Exception when calling CasesApi->export_cases_bulk_handler: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **bulk_export_request** | [**BulkExportRequest**](BulkExportRequest.md)|  | 

### Return type

void (empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Single PDF or ZIP of PDFs |  -  |
**400** | Bad request (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_case**
> TestCaseDetail get_case(project_id, case_id)

Get case

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.test_case_detail import TestCaseDetail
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
    api_instance = vulyk_client.CasesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Case id

    try:
        # Get case
        api_response = api_instance.get_case(project_id, case_id)
        print("The response of CasesApi->get_case:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CasesApi->get_case: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **case_id** | **UUID**| Case id | 

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Case detail |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_case_by_key**
> TestCaseDetail get_case_by_key(key)

Get case by key

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.test_case_detail import TestCaseDetail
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
    api_instance = vulyk_client.CasesApi(api_client)
    key = 'key_example' # str | Human-readable case key (PREFIX-N), case-insensitive

    try:
        # Get case by key
        api_response = api_instance.get_case_by_key(key)
        print("The response of CasesApi->get_case_by_key:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CasesApi->get_case_by_key: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **key** | **str**| Human-readable case key (PREFIX-N), case-insensitive | 

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Case detail |  -  |
**404** | Not found (RFC 9457 problem+json) |  -  |
**410** | Gone (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_version**
> CaseVersion get_version(project_id, case_id, version)

Get version

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.case_version import CaseVersion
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
    api_instance = vulyk_client.CasesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    version = 56 # int | 

    try:
        # Get version
        api_response = api_instance.get_version(project_id, case_id, version)
        print("The response of CasesApi->get_version:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CasesApi->get_version: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **case_id** | **UUID**|  | 
 **version** | **int**|  | 

### Return type

[**CaseVersion**](CaseVersion.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Version snapshot |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_case_results_by_id**
> CaseResultsPage list_case_results_by_id(case_id, run_id=run_id, status=status, user_id=user_id, var_from=var_from, to=to, limit=limit, offset=offset, include_steps=include_steps)

List case results by id

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.case_results_page import CaseResultsPage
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
    api_instance = vulyk_client.CasesApi(api_client)
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID |  (optional)
    status = 'status_example' # str |  (optional)
    user_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID |  (optional)
    var_from = 'var_from_example' # str |  (optional)
    to = 'to_example' # str |  (optional)
    limit = 56 # int |  (optional)
    offset = 56 # int |  (optional)
    include_steps = True # bool |  (optional)

    try:
        # List case results by id
        api_response = api_instance.list_case_results_by_id(case_id, run_id=run_id, status=status, user_id=user_id, var_from=var_from, to=to, limit=limit, offset=offset, include_steps=include_steps)
        print("The response of CasesApi->list_case_results_by_id:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CasesApi->list_case_results_by_id: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **case_id** | **UUID**|  | 
 **run_id** | **UUID**|  | [optional] 
 **status** | **str**|  | [optional] 
 **user_id** | **UUID**|  | [optional] 
 **var_from** | **str**|  | [optional] 
 **to** | **str**|  | [optional] 
 **limit** | **int**|  | [optional] 
 **offset** | **int**|  | [optional] 
 **include_steps** | **bool**|  | [optional] 

### Return type

[**CaseResultsPage**](CaseResultsPage.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Case result history across runs |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_case_results_project**
> CaseResultsPage list_case_results_project(project_id, case_id, run_id=run_id, status=status, user_id=user_id, var_from=var_from, to=to, limit=limit, offset=offset, include_steps=include_steps)

List case results project

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.case_results_page import CaseResultsPage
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
    api_instance = vulyk_client.CasesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    run_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID |  (optional)
    status = 'status_example' # str |  (optional)
    user_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID |  (optional)
    var_from = 'var_from_example' # str |  (optional)
    to = 'to_example' # str |  (optional)
    limit = 56 # int |  (optional)
    offset = 56 # int |  (optional)
    include_steps = True # bool |  (optional)

    try:
        # List case results project
        api_response = api_instance.list_case_results_project(project_id, case_id, run_id=run_id, status=status, user_id=user_id, var_from=var_from, to=to, limit=limit, offset=offset, include_steps=include_steps)
        print("The response of CasesApi->list_case_results_project:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CasesApi->list_case_results_project: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **case_id** | **UUID**|  | 
 **run_id** | **UUID**|  | [optional] 
 **status** | **str**|  | [optional] 
 **user_id** | **UUID**|  | [optional] 
 **var_from** | **str**|  | [optional] 
 **to** | **str**|  | [optional] 
 **limit** | **int**|  | [optional] 
 **offset** | **int**|  | [optional] 
 **include_steps** | **bool**|  | [optional] 

### Return type

[**CaseResultsPage**](CaseResultsPage.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Case result history across runs |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_cases**
> PageTestCaseListItem list_cases(project_id, suite_id=suite_id, direct_only=direct_only, unfiled_only=unfiled_only, q=q, tag=tag, status=status, priority=priority, automated=automated, sort=sort, order=order, cf_ids=cf_ids, cf=cf, limit=limit, offset=offset)

List cases

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.page_test_case_list_item import PageTestCaseListItem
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
    api_instance = vulyk_client.CasesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    suite_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Filter by suite/folder (includes descendants by default) (optional)
    direct_only = True # bool | If true with suite_id, only direct cases in that folder (optional)
    unfiled_only = True # bool | If true, only cases with no suite_id (optional)
    q = 'q_example' # str | Full-text / title search (optional)
    tag = 'tag_example' # str | Filter by tag name (optional)
    status = 'status_example' # str | Filter by status (optional)
    priority = 'priority_example' # str | Filter by priority (optional)
    automated = True # bool | Filter by built-in Automated (true = external_key or last_automation_at set) (optional)
    sort = 'sort_example' # str | Sort field (default|key|title|priority|status|automated|last_run_status|updated_at|created_at|folder|tags|sort_order|cf:<uuid>) (optional)
    order = 'order_example' # str | asc (default) or desc (optional)
    cf_ids = 'cf_ids_example' # str | Comma-separated custom field ids to include on each row (optional)
    cf = 'cf_example' # str | JSON map of custom field_id → value (optional)
    limit = 56 # int | Page size (default 50, max 500) (optional)
    offset = 56 # int | Offset (default 0) (optional)

    try:
        # List cases
        api_response = api_instance.list_cases(project_id, suite_id=suite_id, direct_only=direct_only, unfiled_only=unfiled_only, q=q, tag=tag, status=status, priority=priority, automated=automated, sort=sort, order=order, cf_ids=cf_ids, cf=cf, limit=limit, offset=offset)
        print("The response of CasesApi->list_cases:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CasesApi->list_cases: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **suite_id** | **UUID**| Filter by suite/folder (includes descendants by default) | [optional] 
 **direct_only** | **bool**| If true with suite_id, only direct cases in that folder | [optional] 
 **unfiled_only** | **bool**| If true, only cases with no suite_id | [optional] 
 **q** | **str**| Full-text / title search | [optional] 
 **tag** | **str**| Filter by tag name | [optional] 
 **status** | **str**| Filter by status | [optional] 
 **priority** | **str**| Filter by priority | [optional] 
 **automated** | **bool**| Filter by built-in Automated (true &#x3D; external_key or last_automation_at set) | [optional] 
 **sort** | **str**| Sort field (default|key|title|priority|status|automated|last_run_status|updated_at|created_at|folder|tags|sort_order|cf:&lt;uuid&gt;) | [optional] 
 **order** | **str**| asc (default) or desc | [optional] 
 **cf_ids** | **str**| Comma-separated custom field ids to include on each row | [optional] 
 **cf** | **str**| JSON map of custom field_id → value | [optional] 
 **limit** | **int**| Page size (default 50, max 500) | [optional] 
 **offset** | **int**| Offset (default 0) | [optional] 

### Return type

[**PageTestCaseListItem**](PageTestCaseListItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Paginated cases |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_similar_cases**
> SimilarCasesResponse list_similar_cases(project_id, case_id, limit=limit)

List similar cases

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.similar_cases_response import SimilarCasesResponse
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
    api_instance = vulyk_client.CasesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Case id
    limit = 56 # int | Max neighbors (default 10, max 50) (optional)

    try:
        # List similar cases
        api_response = api_instance.list_similar_cases(project_id, case_id, limit=limit)
        print("The response of CasesApi->list_similar_cases:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CasesApi->list_similar_cases: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **case_id** | **UUID**| Case id | 
 **limit** | **int**| Max neighbors (default 10, max 50) | [optional] 

### Return type

[**SimilarCasesResponse**](SimilarCasesResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Similar cases with field diffs |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_versions**
> List[CaseVersionSummary] list_versions(project_id, case_id)

List versions

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.case_version_summary import CaseVersionSummary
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
    api_instance = vulyk_client.CasesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # List versions
        api_response = api_instance.list_versions(project_id, case_id)
        print("The response of CasesApi->list_versions:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CasesApi->list_versions: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **case_id** | **UUID**|  | 

### Return type

[**List[CaseVersionSummary]**](CaseVersionSummary.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Version history |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **search_cases**
> PageTestCaseListItem search_cases(project_id, q=q, limit=limit, offset=offset)

Search cases

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.page_test_case_list_item import PageTestCaseListItem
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
    api_instance = vulyk_client.CasesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    q = 'q_example' # str | Search query (optional)
    limit = 56 # int |  (optional)
    offset = 56 # int |  (optional)

    try:
        # Search cases
        api_response = api_instance.search_cases(project_id, q=q, limit=limit, offset=offset)
        print("The response of CasesApi->search_cases:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CasesApi->search_cases: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **q** | **str**| Search query | [optional] 
 **limit** | **int**|  | [optional] 
 **offset** | **int**|  | [optional] 

### Return type

[**PageTestCaseListItem**](PageTestCaseListItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | FTS search results |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **set_custom_fields**
> TestCaseDetail set_custom_fields(project_id, case_id, set_custom_field_value)

Set custom fields

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.set_custom_field_value import SetCustomFieldValue
from vulyk_client.models.test_case_detail import TestCaseDetail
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
    api_instance = vulyk_client.CasesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    set_custom_field_value = [vulyk_client.SetCustomFieldValue()] # List[SetCustomFieldValue] | 

    try:
        # Set custom fields
        api_response = api_instance.set_custom_fields(project_id, case_id, set_custom_field_value)
        print("The response of CasesApi->set_custom_fields:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CasesApi->set_custom_fields: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **case_id** | **UUID**|  | 
 **set_custom_field_value** | [**List[SetCustomFieldValue]**](SetCustomFieldValue.md)|  | 

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated case |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **update_case**
> TestCaseDetail update_case(project_id, case_id, update_case)

Update case

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.test_case_detail import TestCaseDetail
from vulyk_client.models.update_case import UpdateCase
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
    api_instance = vulyk_client.CasesApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    case_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Case id
    update_case = vulyk_client.UpdateCase() # UpdateCase | 

    try:
        # Update case
        api_response = api_instance.update_case(project_id, case_id, update_case)
        print("The response of CasesApi->update_case:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling CasesApi->update_case: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **case_id** | **UUID**| Case id | 
 **update_case** | [**UpdateCase**](UpdateCase.md)|  | 

### Return type

[**TestCaseDetail**](TestCaseDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated case |  -  |
**409** | Conflict (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

