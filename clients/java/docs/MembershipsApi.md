# MembershipsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**deleteMembership**](MembershipsApi.md#deleteMembership) | **DELETE** /api/v1/projects/{project_id}/memberships/{membership_id} | Delete membership |
| [**listMemberships**](MembershipsApi.md#listMemberships) | **GET** /api/v1/projects/{project_id}/memberships | List memberships |
| [**updateMembership**](MembershipsApi.md#updateMembership) | **PUT** /api/v1/projects/{project_id}/memberships/{membership_id} | Update membership |
| [**upsertMembership**](MembershipsApi.md#upsertMembership) | **POST** /api/v1/projects/{project_id}/memberships | Upsert membership |


<a id="deleteMembership"></a>
# **deleteMembership**
> deleteMembership(projectId, membershipId)

Delete membership

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.MembershipsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    MembershipsApi apiInstance = new MembershipsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID membershipId = UUID.randomUUID(); // UUID | Membership id
    try {
      apiInstance.deleteMembership(projectId, membershipId);
    } catch (ApiException e) {
      System.err.println("Exception when calling MembershipsApi#deleteMembership");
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
| **projectId** | **UUID**| Project id | |
| **membershipId** | **UUID**| Membership id | |

### Return type

null (empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: Not defined

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **204** | Removed |  -  |

<a id="listMemberships"></a>
# **listMemberships**
> List&lt;MembershipView&gt; listMemberships(projectId)

List memberships

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.MembershipsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    MembershipsApi apiInstance = new MembershipsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    try {
      List<MembershipView> result = apiInstance.listMemberships(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling MembershipsApi#listMemberships");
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
| **projectId** | **UUID**| Project id | |

### Return type

[**List&lt;MembershipView&gt;**](MembershipView.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Project memberships |  -  |

<a id="updateMembership"></a>
# **updateMembership**
> Membership updateMembership(projectId, membershipId, updateMembership)

Update membership

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.MembershipsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    MembershipsApi apiInstance = new MembershipsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UUID membershipId = UUID.randomUUID(); // UUID | Membership id
    UpdateMembership updateMembership = new UpdateMembership(); // UpdateMembership | 
    try {
      Membership result = apiInstance.updateMembership(projectId, membershipId, updateMembership);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling MembershipsApi#updateMembership");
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
| **projectId** | **UUID**| Project id | |
| **membershipId** | **UUID**| Membership id | |
| **updateMembership** | [**UpdateMembership**](UpdateMembership.md)|  | |

### Return type

[**Membership**](Membership.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated membership |  -  |

<a id="upsertMembership"></a>
# **upsertMembership**
> Membership upsertMembership(projectId, upsertMembership)

Upsert membership

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.MembershipsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    MembershipsApi apiInstance = new MembershipsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | Project id
    UpsertMembership upsertMembership = new UpsertMembership(); // UpsertMembership | 
    try {
      Membership result = apiInstance.upsertMembership(projectId, upsertMembership);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling MembershipsApi#upsertMembership");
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
| **projectId** | **UUID**| Project id | |
| **upsertMembership** | [**UpsertMembership**](UpsertMembership.md)|  | |

### Return type

[**Membership**](Membership.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Membership upserted |  -  |

