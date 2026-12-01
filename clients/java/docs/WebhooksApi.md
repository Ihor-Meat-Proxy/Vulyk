# WebhooksApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**automationRepoWebhook**](WebhooksApi.md#automationRepoWebhook) | **POST** /api/v1/webhooks/automation-repos/{repo_id} | Automation repo webhook |
| [**forgejoWebhook**](WebhooksApi.md#forgejoWebhook) | **POST** /api/v1/webhooks/forgejo | Forgejo webhook |
| [**forgejoWebhookForConfig**](WebhooksApi.md#forgejoWebhookForConfig) | **POST** /api/v1/webhooks/forgejo/{config_id} | Forgejo webhook for config |
| [**giteaWebhook**](WebhooksApi.md#giteaWebhook) | **POST** /api/v1/webhooks/gitea | Gitea webhook |
| [**giteaWebhookForConfig**](WebhooksApi.md#giteaWebhookForConfig) | **POST** /api/v1/webhooks/gitea/{config_id} | Gitea webhook for config |
| [**githubWebhook**](WebhooksApi.md#githubWebhook) | **POST** /api/v1/webhooks/github | Github webhook |
| [**githubWebhookForConfig**](WebhooksApi.md#githubWebhookForConfig) | **POST** /api/v1/webhooks/github/{config_id} | Github webhook for config |
| [**gitlabWebhook**](WebhooksApi.md#gitlabWebhook) | **POST** /api/v1/webhooks/gitlab | Gitlab webhook |
| [**gitlabWebhookForConfig**](WebhooksApi.md#gitlabWebhookForConfig) | **POST** /api/v1/webhooks/gitlab/{config_id} | Gitlab webhook for config |


<a id="automationRepoWebhook"></a>
# **automationRepoWebhook**
> WebhookAck automationRepoWebhook(repoId, body)

Automation repo webhook

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.WebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");

    WebhooksApi apiInstance = new WebhooksApi(defaultClient);
    UUID repoId = UUID.randomUUID(); // UUID | Automation repo id
    String body = "body_example"; // String | GitHub push or GitLab Push Hook JSON
    try {
      WebhookAck result = apiInstance.automationRepoWebhook(repoId, body);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling WebhooksApi#automationRepoWebhook");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **repoId** | **UUID**| Automation repo id | |
| **body** | **String**| GitHub push or GitLab Push Hook JSON | |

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
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

<a id="forgejoWebhook"></a>
# **forgejoWebhook**
> WebhookAck forgejoWebhook(body)

Forgejo webhook

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.WebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");

    WebhooksApi apiInstance = new WebhooksApi(defaultClient);
    String body = "body_example"; // String | Forgejo Actions webhook JSON (GitHub-compatible)
    try {
      WebhookAck result = apiInstance.forgejoWebhook(body);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling WebhooksApi#forgejoWebhook");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **body** | **String**| Forgejo Actions webhook JSON (GitHub-compatible) | |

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
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

<a id="forgejoWebhookForConfig"></a>
# **forgejoWebhookForConfig**
> WebhookAck forgejoWebhookForConfig(configId, body)

Forgejo webhook for config

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.WebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");

    WebhooksApi apiInstance = new WebhooksApi(defaultClient);
    UUID configId = UUID.randomUUID(); // UUID | CI config id
    String body = "body_example"; // String | Forgejo Actions webhook JSON
    try {
      WebhookAck result = apiInstance.forgejoWebhookForConfig(configId, body);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling WebhooksApi#forgejoWebhookForConfig");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **configId** | **UUID**| CI config id | |
| **body** | **String**| Forgejo Actions webhook JSON | |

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
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

<a id="giteaWebhook"></a>
# **giteaWebhook**
> WebhookAck giteaWebhook(body)

Gitea webhook

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.WebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");

    WebhooksApi apiInstance = new WebhooksApi(defaultClient);
    String body = "body_example"; // String | Gitea Actions webhook JSON (GitHub-compatible)
    try {
      WebhookAck result = apiInstance.giteaWebhook(body);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling WebhooksApi#giteaWebhook");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **body** | **String**| Gitea Actions webhook JSON (GitHub-compatible) | |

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
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

<a id="giteaWebhookForConfig"></a>
# **giteaWebhookForConfig**
> WebhookAck giteaWebhookForConfig(configId, body)

Gitea webhook for config

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.WebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");

    WebhooksApi apiInstance = new WebhooksApi(defaultClient);
    UUID configId = UUID.randomUUID(); // UUID | CI config id
    String body = "body_example"; // String | Gitea Actions webhook JSON
    try {
      WebhookAck result = apiInstance.giteaWebhookForConfig(configId, body);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling WebhooksApi#giteaWebhookForConfig");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **configId** | **UUID**| CI config id | |
| **body** | **String**| Gitea Actions webhook JSON | |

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
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

<a id="githubWebhook"></a>
# **githubWebhook**
> WebhookAck githubWebhook(body)

Github webhook

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.WebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");

    WebhooksApi apiInstance = new WebhooksApi(defaultClient);
    String body = "body_example"; // String | GitHub webhook JSON payload
    try {
      WebhookAck result = apiInstance.githubWebhook(body);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling WebhooksApi#githubWebhook");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **body** | **String**| GitHub webhook JSON payload | |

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
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

<a id="githubWebhookForConfig"></a>
# **githubWebhookForConfig**
> WebhookAck githubWebhookForConfig(configId, body)

Github webhook for config

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.WebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");

    WebhooksApi apiInstance = new WebhooksApi(defaultClient);
    UUID configId = UUID.randomUUID(); // UUID | CI config id
    String body = "body_example"; // String | GitHub webhook JSON payload
    try {
      WebhookAck result = apiInstance.githubWebhookForConfig(configId, body);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling WebhooksApi#githubWebhookForConfig");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **configId** | **UUID**| CI config id | |
| **body** | **String**| GitHub webhook JSON payload | |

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
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

<a id="gitlabWebhook"></a>
# **gitlabWebhook**
> WebhookAck gitlabWebhook(body)

Gitlab webhook

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.WebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");

    WebhooksApi apiInstance = new WebhooksApi(defaultClient);
    String body = "body_example"; // String | GitLab webhook JSON payload
    try {
      WebhookAck result = apiInstance.gitlabWebhook(body);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling WebhooksApi#gitlabWebhook");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **body** | **String**| GitLab webhook JSON payload | |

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
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

<a id="gitlabWebhookForConfig"></a>
# **gitlabWebhookForConfig**
> WebhookAck gitlabWebhookForConfig(configId, body)

Gitlab webhook for config

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.WebhooksApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");

    WebhooksApi apiInstance = new WebhooksApi(defaultClient);
    UUID configId = UUID.randomUUID(); // UUID | CI config id
    String body = "body_example"; // String | GitLab webhook JSON payload
    try {
      WebhookAck result = apiInstance.gitlabWebhookForConfig(configId, body);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling WebhooksApi#gitlabWebhookForConfig");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **configId** | **UUID**| CI config id | |
| **body** | **String**| GitLab webhook JSON payload | |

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
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

