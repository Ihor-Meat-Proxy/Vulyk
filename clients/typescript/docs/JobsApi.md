# JobsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**getJobJobs**](JobsApi.md#getjobjobs) | **GET** /api/v1/jobs/{id} | Get job |



## getJobJobs

> Job getJobJobs(id)

Get job

### Example

```ts
import {
  Configuration,
  JobsApi,
} from '@vulyk/client';
import type { GetJobJobsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new JobsApi(config);

  const body = {
    // string | Job id
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetJobJobsRequest;

  try {
    const data = await api.getJobJobs(body);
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
| **id** | `string` | Job id | [Defaults to `undefined`] |

### Return type

[**Job**](Job.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Job |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

