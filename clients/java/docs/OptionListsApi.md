# OptionListsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createItem**](OptionListsApi.md#createItem) | **POST** /api/v1/admin/lists/{id}/items | Create item |
| [**createList**](OptionListsApi.md#createList) | **POST** /api/v1/admin/lists | Create list |
| [**deleteItem**](OptionListsApi.md#deleteItem) | **DELETE** /api/v1/admin/lists/{id}/items/{item_id} | Delete item |
| [**deleteList**](OptionListsApi.md#deleteList) | **DELETE** /api/v1/admin/lists/{id} | Delete list |
| [**getList**](OptionListsApi.md#getList) | **GET** /api/v1/admin/lists/{id} | Get list |
| [**listLists**](OptionListsApi.md#listLists) | **GET** /api/v1/admin/lists | List lists |
| [**reorderItems**](OptionListsApi.md#reorderItems) | **PUT** /api/v1/admin/lists/{id}/items/reorder | Reorder items |
| [**updateItem**](OptionListsApi.md#updateItem) | **PUT** /api/v1/admin/lists/{id}/items/{item_id} | Update item |
| [**updateList**](OptionListsApi.md#updateList) | **PUT** /api/v1/admin/lists/{id} | Update list |


<a id="createItem"></a>
# **createItem**
> OptionListItem createItem(id, createOptionListItem)

Create item

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OptionListsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OptionListsApi apiInstance = new OptionListsApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | 
    CreateOptionListItem createOptionListItem = new CreateOptionListItem(); // CreateOptionListItem | 
    try {
      OptionListItem result = apiInstance.createItem(id, createOptionListItem);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OptionListsApi#createItem");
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
| **id** | **UUID**|  | |
| **createOptionListItem** | [**CreateOptionListItem**](CreateOptionListItem.md)|  | |

### Return type

[**OptionListItem**](OptionListItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="createList"></a>
# **createList**
> OptionListDetail createList(createOptionList)

Create list

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OptionListsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OptionListsApi apiInstance = new OptionListsApi(defaultClient);
    CreateOptionList createOptionList = new CreateOptionList(); // CreateOptionList | 
    try {
      OptionListDetail result = apiInstance.createList(createOptionList);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OptionListsApi#createList");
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
| **createOptionList** | [**CreateOptionList**](CreateOptionList.md)|  | |

### Return type

[**OptionListDetail**](OptionListDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="deleteItem"></a>
# **deleteItem**
> deleteItem(id, itemId)

Delete item

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OptionListsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OptionListsApi apiInstance = new OptionListsApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | 
    UUID itemId = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.deleteItem(id, itemId);
    } catch (ApiException e) {
      System.err.println("Exception when calling OptionListsApi#deleteItem");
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
| **id** | **UUID**|  | |
| **itemId** | **UUID**|  | |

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
| **200** | deleted or deprecated |  -  |

<a id="deleteList"></a>
# **deleteList**
> deleteList(id)

Delete list

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OptionListsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OptionListsApi apiInstance = new OptionListsApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.deleteList(id);
    } catch (ApiException e) {
      System.err.println("Exception when calling OptionListsApi#deleteList");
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
| **id** | **UUID**|  | |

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
| **200** | deleted or deactivated |  -  |

<a id="getList"></a>
# **getList**
> OptionListDetail getList(id)

Get list

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OptionListsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OptionListsApi apiInstance = new OptionListsApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | 
    try {
      OptionListDetail result = apiInstance.getList(id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OptionListsApi#getList");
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
| **id** | **UUID**|  | |

### Return type

[**OptionListDetail**](OptionListDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listLists"></a>
# **listLists**
> List&lt;OptionList&gt; listLists()

List lists

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OptionListsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OptionListsApi apiInstance = new OptionListsApi(defaultClient);
    try {
      List<OptionList> result = apiInstance.listLists();
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OptionListsApi#listLists");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters
This endpoint does not need any parameter.

### Return type

[**List&lt;OptionList&gt;**](OptionList.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="reorderItems"></a>
# **reorderItems**
> List&lt;OptionListItem&gt; reorderItems(id, reorderOptionListItems)

Reorder items

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OptionListsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OptionListsApi apiInstance = new OptionListsApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | 
    ReorderOptionListItems reorderOptionListItems = new ReorderOptionListItems(); // ReorderOptionListItems | 
    try {
      List<OptionListItem> result = apiInstance.reorderItems(id, reorderOptionListItems);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OptionListsApi#reorderItems");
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
| **id** | **UUID**|  | |
| **reorderOptionListItems** | [**ReorderOptionListItems**](ReorderOptionListItems.md)|  | |

### Return type

[**List&lt;OptionListItem&gt;**](OptionListItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="updateItem"></a>
# **updateItem**
> OptionListItem updateItem(id, itemId, updateOptionListItem)

Update item

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OptionListsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OptionListsApi apiInstance = new OptionListsApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | 
    UUID itemId = UUID.randomUUID(); // UUID | 
    UpdateOptionListItem updateOptionListItem = new UpdateOptionListItem(); // UpdateOptionListItem | 
    try {
      OptionListItem result = apiInstance.updateItem(id, itemId, updateOptionListItem);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OptionListsApi#updateItem");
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
| **id** | **UUID**|  | |
| **itemId** | **UUID**|  | |
| **updateOptionListItem** | [**UpdateOptionListItem**](UpdateOptionListItem.md)|  | |

### Return type

[**OptionListItem**](OptionListItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="updateList"></a>
# **updateList**
> OptionList updateList(id, updateOptionList)

Update list

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.OptionListsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    OptionListsApi apiInstance = new OptionListsApi(defaultClient);
    UUID id = UUID.randomUUID(); // UUID | 
    UpdateOptionList updateOptionList = new UpdateOptionList(); // UpdateOptionList | 
    try {
      OptionList result = apiInstance.updateList(id, updateOptionList);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OptionListsApi#updateList");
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
| **id** | **UUID**|  | |
| **updateOptionList** | [**UpdateOptionList**](UpdateOptionList.md)|  | |

### Return type

[**OptionList**](OptionList.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

