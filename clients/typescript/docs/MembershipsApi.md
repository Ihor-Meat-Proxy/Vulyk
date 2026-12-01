# MembershipsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**deleteMembership**](MembershipsApi.md#deletemembership) | **DELETE** /api/v1/projects/{project_id}/memberships/{membership_id} | Delete membership |
| [**listMemberships**](MembershipsApi.md#listmemberships) | **GET** /api/v1/projects/{project_id}/memberships | List memberships |
| [**updateMembership**](MembershipsApi.md#updatemembership) | **PUT** /api/v1/projects/{project_id}/memberships/{membership_id} | Update membership |
| [**upsertMembership**](MembershipsApi.md#upsertmembership) | **POST** /api/v1/projects/{project_id}/memberships | Upsert membership |



## deleteMembership

> deleteMembership(projectId, membershipId)

Delete membership

### Example

```ts
import {
  Configuration,
  MembershipsApi,
} from '@vulyk/client';
import type { DeleteMembershipRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new MembershipsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Membership id
    membershipId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteMembershipRequest;

  try {
    const data = await api.deleteMembership(body);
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
| **projectId** | `string` | Project id | [Defaults to `undefined`] |
| **membershipId** | `string` | Membership id | [Defaults to `undefined`] |

### Return type

`void` (Empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **204** | Removed |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listMemberships

> Array&lt;MembershipView&gt; listMemberships(projectId)

List memberships

### Example

```ts
import {
  Configuration,
  MembershipsApi,
} from '@vulyk/client';
import type { ListMembershipsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new MembershipsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies ListMembershipsRequest;

  try {
    const data = await api.listMemberships(body);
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
| **projectId** | `string` | Project id | [Defaults to `undefined`] |

### Return type

[**Array&lt;MembershipView&gt;**](MembershipView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Project memberships |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateMembership

> Membership updateMembership(projectId, membershipId, updateMembership)

Update membership

### Example

```ts
import {
  Configuration,
  MembershipsApi,
} from '@vulyk/client';
import type { UpdateMembershipRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new MembershipsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string | Membership id
    membershipId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateMembership
    updateMembership: ...,
  } satisfies UpdateMembershipRequest;

  try {
    const data = await api.updateMembership(body);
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
| **projectId** | `string` | Project id | [Defaults to `undefined`] |
| **membershipId** | `string` | Membership id | [Defaults to `undefined`] |
| **updateMembership** | [UpdateMembership](UpdateMembership.md) |  | |

### Return type

[**Membership**](Membership.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated membership |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## upsertMembership

> Membership upsertMembership(projectId, upsertMembership)

Upsert membership

### Example

```ts
import {
  Configuration,
  MembershipsApi,
} from '@vulyk/client';
import type { UpsertMembershipRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new MembershipsApi(config);

  const body = {
    // string | Project id
    projectId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpsertMembership
    upsertMembership: ...,
  } satisfies UpsertMembershipRequest;

  try {
    const data = await api.upsertMembership(body);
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
| **projectId** | `string` | Project id | [Defaults to `undefined`] |
| **upsertMembership** | [UpsertMembership](UpsertMembership.md) |  | |

### Return type

[**Membership**](Membership.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Membership upserted |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

