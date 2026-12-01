# vulyk_client.LlmApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**ask_tests**](LlmApi.md#ask_tests) | **POST** /api/v1/projects/{project_id}/llm/ask | Ask tests
[**bulk_review_queue**](LlmApi.md#bulk_review_queue) | **POST** /api/v1/projects/{project_id}/llm/review-queue/bulk | Bulk review queue
[**chat_confirm**](LlmApi.md#chat_confirm) | **POST** /api/v1/projects/{project_id}/llm/chat/confirm | Chat confirm
[**chat_propose**](LlmApi.md#chat_propose) | **POST** /api/v1/projects/{project_id}/llm/chat | Chat propose
[**context_preview**](LlmApi.md#context_preview) | **POST** /api/v1/projects/{project_id}/llm/context-preview | Context preview
[**create_config**](LlmApi.md#create_config) | **POST** /api/v1/projects/{project_id}/llm/configs | Create config
[**create_context_preset**](LlmApi.md#create_context_preset) | **POST** /api/v1/projects/{project_id}/llm/context-presets | Create context preset
[**delete_config**](LlmApi.md#delete_config) | **DELETE** /api/v1/projects/{project_id}/llm/configs/{config_id} | Delete config
[**delete_context_preset**](LlmApi.md#delete_context_preset) | **DELETE** /api/v1/projects/{project_id}/llm/context-presets/{preset_id} | Delete context preset
[**diff_preview**](LlmApi.md#diff_preview) | **POST** /api/v1/projects/{project_id}/llm/diff-preview | Diff preview
[**generate_cases**](LlmApi.md#generate_cases) | **POST** /api/v1/projects/{project_id}/llm/generate-cases | Generate cases
[**generate_cases_from_diff**](LlmApi.md#generate_cases_from_diff) | **POST** /api/v1/projects/{project_id}/llm/generate-cases-from-diff | Generate cases from diff
[**generate_code**](LlmApi.md#generate_code) | **POST** /api/v1/projects/{project_id}/llm/generate-code | Generate code
[**get_config**](LlmApi.md#get_config) | **GET** /api/v1/projects/{project_id}/llm/configs/{config_id} | Get config
[**get_context_preset**](LlmApi.md#get_context_preset) | **GET** /api/v1/projects/{project_id}/llm/context-presets/{preset_id} | Get context preset
[**list_chat_tools**](LlmApi.md#list_chat_tools) | **GET** /api/v1/llm/chat-tools | List chat tools
[**list_configs**](LlmApi.md#list_configs) | **GET** /api/v1/projects/{project_id}/llm/configs | List configs
[**list_context_presets**](LlmApi.md#list_context_presets) | **GET** /api/v1/projects/{project_id}/llm/context-presets | List context presets
[**list_provider_kinds**](LlmApi.md#list_provider_kinds) | **GET** /api/v1/llm/providers | List provider kinds
[**list_review_queue**](LlmApi.md#list_review_queue) | **GET** /api/v1/projects/{project_id}/llm/review-queue | List review queue
[**update_config**](LlmApi.md#update_config) | **PUT** /api/v1/projects/{project_id}/llm/configs/{config_id} | Update config
[**update_context_preset**](LlmApi.md#update_context_preset) | **PUT** /api/v1/projects/{project_id}/llm/context-presets/{preset_id} | Update context preset


# **ask_tests**
> AskTestsResponse ask_tests(project_id, ask_tests_request)

Ask tests

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.ask_tests_request import AskTestsRequest
from vulyk_client.models.ask_tests_response import AskTestsResponse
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    ask_tests_request = vulyk_client.AskTestsRequest() # AskTestsRequest | 

    try:
        # Ask tests
        api_response = api_instance.ask_tests(project_id, ask_tests_request)
        print("The response of LlmApi->ask_tests:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->ask_tests: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **ask_tests_request** | [**AskTestsRequest**](AskTestsRequest.md)|  | 

### Return type

[**AskTestsResponse**](AskTestsResponse.md)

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

# **bulk_review_queue**
> ReviewQueueBulkResponse bulk_review_queue(project_id, review_queue_bulk_request)

Bulk review queue

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.review_queue_bulk_request import ReviewQueueBulkRequest
from vulyk_client.models.review_queue_bulk_response import ReviewQueueBulkResponse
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    review_queue_bulk_request = vulyk_client.ReviewQueueBulkRequest() # ReviewQueueBulkRequest | 

    try:
        # Bulk review queue
        api_response = api_instance.bulk_review_queue(project_id, review_queue_bulk_request)
        print("The response of LlmApi->bulk_review_queue:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->bulk_review_queue: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **review_queue_bulk_request** | [**ReviewQueueBulkRequest**](ReviewQueueBulkRequest.md)|  | 

### Return type

[**ReviewQueueBulkResponse**](ReviewQueueBulkResponse.md)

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

# **chat_confirm**
> ChatConfirmResponse chat_confirm(project_id, chat_confirm_request)

Chat confirm

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.chat_confirm_request import ChatConfirmRequest
from vulyk_client.models.chat_confirm_response import ChatConfirmResponse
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    chat_confirm_request = vulyk_client.ChatConfirmRequest() # ChatConfirmRequest | 

    try:
        # Chat confirm
        api_response = api_instance.chat_confirm(project_id, chat_confirm_request)
        print("The response of LlmApi->chat_confirm:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->chat_confirm: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **chat_confirm_request** | [**ChatConfirmRequest**](ChatConfirmRequest.md)|  | 

### Return type

[**ChatConfirmResponse**](ChatConfirmResponse.md)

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

# **chat_propose**
> ChatProposeResponse chat_propose(project_id, chat_propose_request)

Chat propose

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.chat_propose_request import ChatProposeRequest
from vulyk_client.models.chat_propose_response import ChatProposeResponse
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    chat_propose_request = vulyk_client.ChatProposeRequest() # ChatProposeRequest | 

    try:
        # Chat propose
        api_response = api_instance.chat_propose(project_id, chat_propose_request)
        print("The response of LlmApi->chat_propose:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->chat_propose: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **chat_propose_request** | [**ChatProposeRequest**](ChatProposeRequest.md)|  | 

### Return type

[**ChatProposeResponse**](ChatProposeResponse.md)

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

# **context_preview**
> LlmContextPreviewResponse context_preview(project_id, llm_context_selection)

Context preview

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.llm_context_preview_response import LlmContextPreviewResponse
from vulyk_client.models.llm_context_selection import LlmContextSelection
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    llm_context_selection = vulyk_client.LlmContextSelection() # LlmContextSelection | 

    try:
        # Context preview
        api_response = api_instance.context_preview(project_id, llm_context_selection)
        print("The response of LlmApi->context_preview:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->context_preview: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **llm_context_selection** | [**LlmContextSelection**](LlmContextSelection.md)|  | 

### Return type

[**LlmContextPreviewResponse**](LlmContextPreviewResponse.md)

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

# **create_config**
> LlmConfigPublic create_config(project_id, create_llm_config)

Create config

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.create_llm_config import CreateLlmConfig
from vulyk_client.models.llm_config_public import LlmConfigPublic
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    create_llm_config = vulyk_client.CreateLlmConfig() # CreateLlmConfig | 

    try:
        # Create config
        api_response = api_instance.create_config(project_id, create_llm_config)
        print("The response of LlmApi->create_config:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->create_config: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **create_llm_config** | [**CreateLlmConfig**](CreateLlmConfig.md)|  | 

### Return type

[**LlmConfigPublic**](LlmConfigPublic.md)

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

# **create_context_preset**
> LlmContextPreset create_context_preset(project_id, create_llm_context_preset)

Create context preset

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.create_llm_context_preset import CreateLlmContextPreset
from vulyk_client.models.llm_context_preset import LlmContextPreset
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    create_llm_context_preset = vulyk_client.CreateLlmContextPreset() # CreateLlmContextPreset | 

    try:
        # Create context preset
        api_response = api_instance.create_context_preset(project_id, create_llm_context_preset)
        print("The response of LlmApi->create_context_preset:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->create_context_preset: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **create_llm_context_preset** | [**CreateLlmContextPreset**](CreateLlmContextPreset.md)|  | 

### Return type

[**LlmContextPreset**](LlmContextPreset.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | OK |  -  |
**409** | Conflict (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **delete_config**
> delete_config(project_id, config_id)

Delete config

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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    config_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Config id

    try:
        # Delete config
        api_instance.delete_config(project_id, config_id)
    except Exception as e:
        print("Exception when calling LlmApi->delete_config: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **config_id** | **UUID**| Config id | 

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

# **delete_context_preset**
> delete_context_preset(project_id, preset_id)

Delete context preset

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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    preset_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # Delete context preset
        api_instance.delete_context_preset(project_id, preset_id)
    except Exception as e:
        print("Exception when calling LlmApi->delete_context_preset: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **preset_id** | **UUID**|  | 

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

# **diff_preview**
> DiffPreviewResponse diff_preview(project_id, diff_preview_request)

Diff preview

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.diff_preview_request import DiffPreviewRequest
from vulyk_client.models.diff_preview_response import DiffPreviewResponse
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    diff_preview_request = vulyk_client.DiffPreviewRequest() # DiffPreviewRequest | 

    try:
        # Diff preview
        api_response = api_instance.diff_preview(project_id, diff_preview_request)
        print("The response of LlmApi->diff_preview:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->diff_preview: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **diff_preview_request** | [**DiffPreviewRequest**](DiffPreviewRequest.md)|  | 

### Return type

[**DiffPreviewResponse**](DiffPreviewResponse.md)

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

# **generate_cases**
> GenerateCasesResponse generate_cases(project_id, generate_cases_request)

Generate cases

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.generate_cases_request import GenerateCasesRequest
from vulyk_client.models.generate_cases_response import GenerateCasesResponse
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    generate_cases_request = vulyk_client.GenerateCasesRequest() # GenerateCasesRequest | 

    try:
        # Generate cases
        api_response = api_instance.generate_cases(project_id, generate_cases_request)
        print("The response of LlmApi->generate_cases:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->generate_cases: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **generate_cases_request** | [**GenerateCasesRequest**](GenerateCasesRequest.md)|  | 

### Return type

[**GenerateCasesResponse**](GenerateCasesResponse.md)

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

# **generate_cases_from_diff**
> GenerateCasesFromDiffResponse generate_cases_from_diff(project_id, generate_cases_from_diff_request)

Generate cases from diff

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.generate_cases_from_diff_request import GenerateCasesFromDiffRequest
from vulyk_client.models.generate_cases_from_diff_response import GenerateCasesFromDiffResponse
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    generate_cases_from_diff_request = vulyk_client.GenerateCasesFromDiffRequest() # GenerateCasesFromDiffRequest | 

    try:
        # Generate cases from diff
        api_response = api_instance.generate_cases_from_diff(project_id, generate_cases_from_diff_request)
        print("The response of LlmApi->generate_cases_from_diff:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->generate_cases_from_diff: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **generate_cases_from_diff_request** | [**GenerateCasesFromDiffRequest**](GenerateCasesFromDiffRequest.md)|  | 

### Return type

[**GenerateCasesFromDiffResponse**](GenerateCasesFromDiffResponse.md)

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

# **generate_code**
> GenerateCodeResponse generate_code(project_id, generate_code_request)

Generate code

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.generate_code_request import GenerateCodeRequest
from vulyk_client.models.generate_code_response import GenerateCodeResponse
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    generate_code_request = vulyk_client.GenerateCodeRequest() # GenerateCodeRequest | 

    try:
        # Generate code
        api_response = api_instance.generate_code(project_id, generate_code_request)
        print("The response of LlmApi->generate_code:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->generate_code: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **generate_code_request** | [**GenerateCodeRequest**](GenerateCodeRequest.md)|  | 

### Return type

[**GenerateCodeResponse**](GenerateCodeResponse.md)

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

# **get_config**
> LlmConfigPublic get_config(project_id, config_id)

Get config

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.llm_config_public import LlmConfigPublic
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    config_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Config id

    try:
        # Get config
        api_response = api_instance.get_config(project_id, config_id)
        print("The response of LlmApi->get_config:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->get_config: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **config_id** | **UUID**| Config id | 

### Return type

[**LlmConfigPublic**](LlmConfigPublic.md)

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

# **get_context_preset**
> LlmContextPreset get_context_preset(project_id, preset_id)

Get context preset

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.llm_context_preset import LlmContextPreset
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    preset_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # Get context preset
        api_response = api_instance.get_context_preset(project_id, preset_id)
        print("The response of LlmApi->get_context_preset:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->get_context_preset: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **preset_id** | **UUID**|  | 

### Return type

[**LlmContextPreset**](LlmContextPreset.md)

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

# **list_chat_tools**
> list_chat_tools()

List chat tools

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
    api_instance = vulyk_client.LlmApi(api_client)

    try:
        # List chat tools
        api_instance.list_chat_tools()
    except Exception as e:
        print("Exception when calling LlmApi->list_chat_tools: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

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
**200** | Tool / JSON-schema catalog for chat propose |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_configs**
> List[LlmConfigPublic] list_configs(project_id)

List configs

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.llm_config_public import LlmConfigPublic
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id

    try:
        # List configs
        api_response = api_instance.list_configs(project_id)
        print("The response of LlmApi->list_configs:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->list_configs: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 

### Return type

[**List[LlmConfigPublic]**](LlmConfigPublic.md)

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

# **list_context_presets**
> List[LlmContextPreset] list_context_presets(project_id)

List context presets

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.llm_context_preset import LlmContextPreset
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # List context presets
        api_response = api_instance.list_context_presets(project_id)
        print("The response of LlmApi->list_context_presets:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->list_context_presets: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 

### Return type

[**List[LlmContextPreset]**](LlmContextPreset.md)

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

# **list_provider_kinds**
> List[ProviderKindInfo] list_provider_kinds()

List provider kinds

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.provider_kind_info import ProviderKindInfo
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
    api_instance = vulyk_client.LlmApi(api_client)

    try:
        # List provider kinds
        api_response = api_instance.list_provider_kinds()
        print("The response of LlmApi->list_provider_kinds:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->list_provider_kinds: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**List[ProviderKindInfo]**](ProviderKindInfo.md)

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

# **list_review_queue**
> PageReviewQueueItem list_review_queue(project_id, source=source, model=model, limit=limit, offset=offset)

List review queue

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.page_review_queue_item import PageReviewQueueItem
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    source = 'source_example' # str | Filter by generation source: `requirements` | `diff` | `chat` | `other`. (optional)
    model = 'model_example' # str | Filter by exact `llm_model`. (optional)
    limit = 56 # int |  (optional)
    offset = 56 # int |  (optional)

    try:
        # List review queue
        api_response = api_instance.list_review_queue(project_id, source=source, model=model, limit=limit, offset=offset)
        print("The response of LlmApi->list_review_queue:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->list_review_queue: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **source** | **str**| Filter by generation source: &#x60;requirements&#x60; | &#x60;diff&#x60; | &#x60;chat&#x60; | &#x60;other&#x60;. | [optional] 
 **model** | **str**| Filter by exact &#x60;llm_model&#x60;. | [optional] 
 **limit** | **int**|  | [optional] 
 **offset** | **int**|  | [optional] 

### Return type

[**PageReviewQueueItem**](PageReviewQueueItem.md)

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

# **update_config**
> LlmConfigPublic update_config(project_id, config_id, update_llm_config)

Update config

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.llm_config_public import LlmConfigPublic
from vulyk_client.models.update_llm_config import UpdateLlmConfig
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Project id
    config_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Config id
    update_llm_config = vulyk_client.UpdateLlmConfig() # UpdateLlmConfig | 

    try:
        # Update config
        api_response = api_instance.update_config(project_id, config_id, update_llm_config)
        print("The response of LlmApi->update_config:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->update_config: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**| Project id | 
 **config_id** | **UUID**| Config id | 
 **update_llm_config** | [**UpdateLlmConfig**](UpdateLlmConfig.md)|  | 

### Return type

[**LlmConfigPublic**](LlmConfigPublic.md)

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

# **update_context_preset**
> LlmContextPreset update_context_preset(project_id, preset_id, update_llm_context_preset)

Update context preset

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.llm_context_preset import LlmContextPreset
from vulyk_client.models.update_llm_context_preset import UpdateLlmContextPreset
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
    api_instance = vulyk_client.LlmApi(api_client)
    project_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    preset_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 
    update_llm_context_preset = vulyk_client.UpdateLlmContextPreset() # UpdateLlmContextPreset | 

    try:
        # Update context preset
        api_response = api_instance.update_context_preset(project_id, preset_id, update_llm_context_preset)
        print("The response of LlmApi->update_context_preset:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling LlmApi->update_context_preset: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **project_id** | **UUID**|  | 
 **preset_id** | **UUID**|  | 
 **update_llm_context_preset** | [**UpdateLlmContextPreset**](UpdateLlmContextPreset.md)|  | 

### Return type

[**LlmContextPreset**](LlmContextPreset.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | OK |  -  |
**409** | Conflict (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

