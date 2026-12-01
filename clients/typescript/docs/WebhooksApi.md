# WebhooksApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**automationRepoWebhook**](WebhooksApi.md#automationrepowebhook) | **POST** /api/v1/webhooks/automation-repos/{repo_id} | Automation repo webhook |
| [**forgejoWebhook**](WebhooksApi.md#forgejowebhook) | **POST** /api/v1/webhooks/forgejo | Forgejo webhook |
| [**forgejoWebhookForConfig**](WebhooksApi.md#forgejowebhookforconfig) | **POST** /api/v1/webhooks/forgejo/{config_id} | Forgejo webhook for config |
| [**giteaWebhook**](WebhooksApi.md#giteawebhook) | **POST** /api/v1/webhooks/gitea | Gitea webhook |
| [**giteaWebhookForConfig**](WebhooksApi.md#giteawebhookforconfig) | **POST** /api/v1/webhooks/gitea/{config_id} | Gitea webhook for config |
| [**githubWebhook**](WebhooksApi.md#githubwebhook) | **POST** /api/v1/webhooks/github | Github webhook |
| [**githubWebhookForConfig**](WebhooksApi.md#githubwebhookforconfig) | **POST** /api/v1/webhooks/github/{config_id} | Github webhook for config |
| [**gitlabWebhook**](WebhooksApi.md#gitlabwebhook) | **POST** /api/v1/webhooks/gitlab | Gitlab webhook |
| [**gitlabWebhookForConfig**](WebhooksApi.md#gitlabwebhookforconfig) | **POST** /api/v1/webhooks/gitlab/{config_id} | Gitlab webhook for config |



## automationRepoWebhook

> WebhookAck automationRepoWebhook(repoId, body)

Automation repo webhook

### Example

```ts
import {
  Configuration,
  WebhooksApi,
} from '@vulyk/client';
import type { AutomationRepoWebhookRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const api = new WebhooksApi();

  const body = {
    // string | Automation repo id
    repoId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | GitHub push or GitLab Push Hook JSON
    body: body_example,
  } satisfies AutomationRepoWebhookRequest;

  try {
    const data = await api.automationRepoWebhook(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **repoId** | `string` | Automation repo id | [Defaults to `undefined`] |
| **body** | `string` | GitHub push or GitLab Push Hook JSON | |

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## forgejoWebhook

> WebhookAck forgejoWebhook(body)

Forgejo webhook

### Example

```ts
import {
  Configuration,
  WebhooksApi,
} from '@vulyk/client';
import type { ForgejoWebhookRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const api = new WebhooksApi();

  const body = {
    // string | Forgejo Actions webhook JSON (GitHub-compatible)
    body: body_example,
  } satisfies ForgejoWebhookRequest;

  try {
    const data = await api.forgejoWebhook(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **body** | `string` | Forgejo Actions webhook JSON (GitHub-compatible) | |

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## forgejoWebhookForConfig

> WebhookAck forgejoWebhookForConfig(configId, body)

Forgejo webhook for config

### Example

```ts
import {
  Configuration,
  WebhooksApi,
} from '@vulyk/client';
import type { ForgejoWebhookForConfigRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const api = new WebhooksApi();

  const body = {
    // string | CI config id
    configId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Forgejo Actions webhook JSON
    body: body_example,
  } satisfies ForgejoWebhookForConfigRequest;

  try {
    const data = await api.forgejoWebhookForConfig(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **configId** | `string` | CI config id | [Defaults to `undefined`] |
| **body** | `string` | Forgejo Actions webhook JSON | |

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## giteaWebhook

> WebhookAck giteaWebhook(body)

Gitea webhook

### Example

```ts
import {
  Configuration,
  WebhooksApi,
} from '@vulyk/client';
import type { GiteaWebhookRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const api = new WebhooksApi();

  const body = {
    // string | Gitea Actions webhook JSON (GitHub-compatible)
    body: body_example,
  } satisfies GiteaWebhookRequest;

  try {
    const data = await api.giteaWebhook(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **body** | `string` | Gitea Actions webhook JSON (GitHub-compatible) | |

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## giteaWebhookForConfig

> WebhookAck giteaWebhookForConfig(configId, body)

Gitea webhook for config

### Example

```ts
import {
  Configuration,
  WebhooksApi,
} from '@vulyk/client';
import type { GiteaWebhookForConfigRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const api = new WebhooksApi();

  const body = {
    // string | CI config id
    configId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Gitea Actions webhook JSON
    body: body_example,
  } satisfies GiteaWebhookForConfigRequest;

  try {
    const data = await api.giteaWebhookForConfig(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **configId** | `string` | CI config id | [Defaults to `undefined`] |
| **body** | `string` | Gitea Actions webhook JSON | |

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## githubWebhook

> WebhookAck githubWebhook(body)

Github webhook

### Example

```ts
import {
  Configuration,
  WebhooksApi,
} from '@vulyk/client';
import type { GithubWebhookRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const api = new WebhooksApi();

  const body = {
    // string | GitHub webhook JSON payload
    body: body_example,
  } satisfies GithubWebhookRequest;

  try {
    const data = await api.githubWebhook(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **body** | `string` | GitHub webhook JSON payload | |

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## githubWebhookForConfig

> WebhookAck githubWebhookForConfig(configId, body)

Github webhook for config

### Example

```ts
import {
  Configuration,
  WebhooksApi,
} from '@vulyk/client';
import type { GithubWebhookForConfigRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const api = new WebhooksApi();

  const body = {
    // string | CI config id
    configId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | GitHub webhook JSON payload
    body: body_example,
  } satisfies GithubWebhookForConfigRequest;

  try {
    const data = await api.githubWebhookForConfig(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **configId** | `string` | CI config id | [Defaults to `undefined`] |
| **body** | `string` | GitHub webhook JSON payload | |

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## gitlabWebhook

> WebhookAck gitlabWebhook(body)

Gitlab webhook

### Example

```ts
import {
  Configuration,
  WebhooksApi,
} from '@vulyk/client';
import type { GitlabWebhookRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const api = new WebhooksApi();

  const body = {
    // string | GitLab webhook JSON payload
    body: body_example,
  } satisfies GitlabWebhookRequest;

  try {
    const data = await api.gitlabWebhook(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **body** | `string` | GitLab webhook JSON payload | |

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## gitlabWebhookForConfig

> WebhookAck gitlabWebhookForConfig(configId, body)

Gitlab webhook for config

### Example

```ts
import {
  Configuration,
  WebhooksApi,
} from '@vulyk/client';
import type { GitlabWebhookForConfigRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const api = new WebhooksApi();

  const body = {
    // string | CI config id
    configId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | GitLab webhook JSON payload
    body: body_example,
  } satisfies GitlabWebhookForConfigRequest;

  try {
    const data = await api.gitlabWebhookForConfig(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **configId** | `string` | CI config id | [Defaults to `undefined`] |
| **body** | `string` | GitLab webhook JSON payload | |

### Return type

[**WebhookAck**](WebhookAck.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`, `application/problem+json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Webhook accepted |  -  |
| **401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

