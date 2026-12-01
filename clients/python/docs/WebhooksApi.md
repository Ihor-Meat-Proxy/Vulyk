# vulyk_client.WebhooksApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**automation_repo_webhook**](WebhooksApi.md#automation_repo_webhook) | **POST** /api/v1/webhooks/automation-repos/{repo_id} | Automation repo webhook
[**forgejo_webhook**](WebhooksApi.md#forgejo_webhook) | **POST** /api/v1/webhooks/forgejo | Forgejo webhook
[**forgejo_webhook_for_config**](WebhooksApi.md#forgejo_webhook_for_config) | **POST** /api/v1/webhooks/forgejo/{config_id} | Forgejo webhook for config
[**gitea_webhook**](WebhooksApi.md#gitea_webhook) | **POST** /api/v1/webhooks/gitea | Gitea webhook
[**gitea_webhook_for_config**](WebhooksApi.md#gitea_webhook_for_config) | **POST** /api/v1/webhooks/gitea/{config_id} | Gitea webhook for config
[**github_webhook**](WebhooksApi.md#github_webhook) | **POST** /api/v1/webhooks/github | Github webhook
[**github_webhook_for_config**](WebhooksApi.md#github_webhook_for_config) | **POST** /api/v1/webhooks/github/{config_id} | Github webhook for config
[**gitlab_webhook**](WebhooksApi.md#gitlab_webhook) | **POST** /api/v1/webhooks/gitlab | Gitlab webhook
[**gitlab_webhook_for_config**](WebhooksApi.md#gitlab_webhook_for_config) | **POST** /api/v1/webhooks/gitlab/{config_id} | Gitlab webhook for config


# **automation_repo_webhook**
> WebhookAck automation_repo_webhook(repo_id, body)

Automation repo webhook

### Example


```python
import vulyk_client
from vulyk_client.models.webhook_ack import WebhookAck
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)


# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.WebhooksApi(api_client)
    repo_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Automation repo id
    body = 'body_example' # str | GitHub push or GitLab Push Hook JSON

    try:
        # Automation repo webhook
        api_response = api_instance.automation_repo_webhook(repo_id, body)
        print("The response of WebhooksApi->automation_repo_webhook:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling WebhooksApi->automation_repo_webhook: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **repo_id** | **UUID**| Automation repo id | 
 **body** | **str**| GitHub push or GitLab Push Hook JSON | 

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Webhook accepted |  -  |
**401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **forgejo_webhook**
> WebhookAck forgejo_webhook(body)

Forgejo webhook

### Example


```python
import vulyk_client
from vulyk_client.models.webhook_ack import WebhookAck
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)


# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.WebhooksApi(api_client)
    body = 'body_example' # str | Forgejo Actions webhook JSON (GitHub-compatible)

    try:
        # Forgejo webhook
        api_response = api_instance.forgejo_webhook(body)
        print("The response of WebhooksApi->forgejo_webhook:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling WebhooksApi->forgejo_webhook: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **body** | **str**| Forgejo Actions webhook JSON (GitHub-compatible) | 

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Webhook accepted |  -  |
**401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **forgejo_webhook_for_config**
> WebhookAck forgejo_webhook_for_config(config_id, body)

Forgejo webhook for config

### Example


```python
import vulyk_client
from vulyk_client.models.webhook_ack import WebhookAck
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)


# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.WebhooksApi(api_client)
    config_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | CI config id
    body = 'body_example' # str | Forgejo Actions webhook JSON

    try:
        # Forgejo webhook for config
        api_response = api_instance.forgejo_webhook_for_config(config_id, body)
        print("The response of WebhooksApi->forgejo_webhook_for_config:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling WebhooksApi->forgejo_webhook_for_config: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **config_id** | **UUID**| CI config id | 
 **body** | **str**| Forgejo Actions webhook JSON | 

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Webhook accepted |  -  |
**401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **gitea_webhook**
> WebhookAck gitea_webhook(body)

Gitea webhook

### Example


```python
import vulyk_client
from vulyk_client.models.webhook_ack import WebhookAck
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)


# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.WebhooksApi(api_client)
    body = 'body_example' # str | Gitea Actions webhook JSON (GitHub-compatible)

    try:
        # Gitea webhook
        api_response = api_instance.gitea_webhook(body)
        print("The response of WebhooksApi->gitea_webhook:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling WebhooksApi->gitea_webhook: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **body** | **str**| Gitea Actions webhook JSON (GitHub-compatible) | 

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Webhook accepted |  -  |
**401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **gitea_webhook_for_config**
> WebhookAck gitea_webhook_for_config(config_id, body)

Gitea webhook for config

### Example


```python
import vulyk_client
from vulyk_client.models.webhook_ack import WebhookAck
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)


# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.WebhooksApi(api_client)
    config_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | CI config id
    body = 'body_example' # str | Gitea Actions webhook JSON

    try:
        # Gitea webhook for config
        api_response = api_instance.gitea_webhook_for_config(config_id, body)
        print("The response of WebhooksApi->gitea_webhook_for_config:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling WebhooksApi->gitea_webhook_for_config: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **config_id** | **UUID**| CI config id | 
 **body** | **str**| Gitea Actions webhook JSON | 

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Webhook accepted |  -  |
**401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **github_webhook**
> WebhookAck github_webhook(body)

Github webhook

### Example


```python
import vulyk_client
from vulyk_client.models.webhook_ack import WebhookAck
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)


# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.WebhooksApi(api_client)
    body = 'body_example' # str | GitHub webhook JSON payload

    try:
        # Github webhook
        api_response = api_instance.github_webhook(body)
        print("The response of WebhooksApi->github_webhook:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling WebhooksApi->github_webhook: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **body** | **str**| GitHub webhook JSON payload | 

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Webhook accepted |  -  |
**401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **github_webhook_for_config**
> WebhookAck github_webhook_for_config(config_id, body)

Github webhook for config

### Example


```python
import vulyk_client
from vulyk_client.models.webhook_ack import WebhookAck
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)


# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.WebhooksApi(api_client)
    config_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | CI config id
    body = 'body_example' # str | GitHub webhook JSON payload

    try:
        # Github webhook for config
        api_response = api_instance.github_webhook_for_config(config_id, body)
        print("The response of WebhooksApi->github_webhook_for_config:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling WebhooksApi->github_webhook_for_config: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **config_id** | **UUID**| CI config id | 
 **body** | **str**| GitHub webhook JSON payload | 

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Webhook accepted |  -  |
**401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **gitlab_webhook**
> WebhookAck gitlab_webhook(body)

Gitlab webhook

### Example


```python
import vulyk_client
from vulyk_client.models.webhook_ack import WebhookAck
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)


# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.WebhooksApi(api_client)
    body = 'body_example' # str | GitLab webhook JSON payload

    try:
        # Gitlab webhook
        api_response = api_instance.gitlab_webhook(body)
        print("The response of WebhooksApi->gitlab_webhook:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling WebhooksApi->gitlab_webhook: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **body** | **str**| GitLab webhook JSON payload | 

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Webhook accepted |  -  |
**401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **gitlab_webhook_for_config**
> WebhookAck gitlab_webhook_for_config(config_id, body)

Gitlab webhook for config

### Example


```python
import vulyk_client
from vulyk_client.models.webhook_ack import WebhookAck
from vulyk_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to http://localhost
# See configuration.py for a list of all supported configuration parameters.
configuration = vulyk_client.Configuration(
    host = "http://localhost"
)


# Enter a context with an instance of the API client
with vulyk_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = vulyk_client.WebhooksApi(api_client)
    config_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | CI config id
    body = 'body_example' # str | GitLab webhook JSON payload

    try:
        # Gitlab webhook for config
        api_response = api_instance.gitlab_webhook_for_config(config_id, body)
        print("The response of WebhooksApi->gitlab_webhook_for_config:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling WebhooksApi->gitlab_webhook_for_config: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **config_id** | **UUID**| CI config id | 
 **body** | **str**| GitLab webhook JSON payload | 

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Webhook accepted |  -  |
**401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

