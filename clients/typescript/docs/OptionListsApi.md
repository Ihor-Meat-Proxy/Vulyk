# OptionListsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**createItem**](OptionListsApi.md#createitem) | **POST** /api/v1/admin/lists/{id}/items | Create item |
| [**createList**](OptionListsApi.md#createlist) | **POST** /api/v1/admin/lists | Create list |
| [**deleteItem**](OptionListsApi.md#deleteitem) | **DELETE** /api/v1/admin/lists/{id}/items/{item_id} | Delete item |
| [**deleteList**](OptionListsApi.md#deletelist) | **DELETE** /api/v1/admin/lists/{id} | Delete list |
| [**getList**](OptionListsApi.md#getlist) | **GET** /api/v1/admin/lists/{id} | Get list |
| [**listLists**](OptionListsApi.md#listlists) | **GET** /api/v1/admin/lists | List lists |
| [**reorderItems**](OptionListsApi.md#reorderitems) | **PUT** /api/v1/admin/lists/{id}/items/reorder | Reorder items |
| [**updateItem**](OptionListsApi.md#updateitem) | **PUT** /api/v1/admin/lists/{id}/items/{item_id} | Update item |
| [**updateList**](OptionListsApi.md#updatelist) | **PUT** /api/v1/admin/lists/{id} | Update list |



## createItem

> OptionListItem createItem(id, createOptionListItem)

Create item

### Example

```ts
import {
  Configuration,
  OptionListsApi,
} from '@vulyk/client';
import type { CreateItemRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OptionListsApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // CreateOptionListItem
    createOptionListItem: ...,
  } satisfies CreateItemRequest;

  try {
    const data = await api.createItem(body);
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
| **id** | `string` |  | [Defaults to `undefined`] |
| **createOptionListItem** | [CreateOptionListItem](CreateOptionListItem.md) |  | |

### Return type

[**OptionListItem**](OptionListItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## createList

> OptionListDetail createList(createOptionList)

Create list

### Example

```ts
import {
  Configuration,
  OptionListsApi,
} from '@vulyk/client';
import type { CreateListRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OptionListsApi(config);

  const body = {
    // CreateOptionList
    createOptionList: ...,
  } satisfies CreateListRequest;

  try {
    const data = await api.createList(body);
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
| **createOptionList** | [CreateOptionList](CreateOptionList.md) |  | |

### Return type

[**OptionListDetail**](OptionListDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## deleteItem

> deleteItem(id, itemId)

Delete item

### Example

```ts
import {
  Configuration,
  OptionListsApi,
} from '@vulyk/client';
import type { DeleteItemRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OptionListsApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    itemId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteItemRequest;

  try {
    const data = await api.deleteItem(body);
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
| **id** | `string` |  | [Defaults to `undefined`] |
| **itemId** | `string` |  | [Defaults to `undefined`] |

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
| **200** | deleted or deprecated |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## deleteList

> deleteList(id)

Delete list

### Example

```ts
import {
  Configuration,
  OptionListsApi,
} from '@vulyk/client';
import type { DeleteListRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OptionListsApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies DeleteListRequest;

  try {
    const data = await api.deleteList(body);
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
| **id** | `string` |  | [Defaults to `undefined`] |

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
| **200** | deleted or deactivated |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## getList

> OptionListDetail getList(id)

Get list

### Example

```ts
import {
  Configuration,
  OptionListsApi,
} from '@vulyk/client';
import type { GetListRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OptionListsApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
  } satisfies GetListRequest;

  try {
    const data = await api.getList(body);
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
| **id** | `string` |  | [Defaults to `undefined`] |

### Return type

[**OptionListDetail**](OptionListDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## listLists

> Array&lt;OptionList&gt; listLists()

List lists

### Example

```ts
import {
  Configuration,
  OptionListsApi,
} from '@vulyk/client';
import type { ListListsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OptionListsApi(config);

  try {
    const data = await api.listLists();
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**Array&lt;OptionList&gt;**](OptionList.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## reorderItems

> Array&lt;OptionListItem&gt; reorderItems(id, reorderOptionListItems)

Reorder items

### Example

```ts
import {
  Configuration,
  OptionListsApi,
} from '@vulyk/client';
import type { ReorderItemsRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OptionListsApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // ReorderOptionListItems
    reorderOptionListItems: ...,
  } satisfies ReorderItemsRequest;

  try {
    const data = await api.reorderItems(body);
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
| **id** | `string` |  | [Defaults to `undefined`] |
| **reorderOptionListItems** | [ReorderOptionListItems](ReorderOptionListItems.md) |  | |

### Return type

[**Array&lt;OptionListItem&gt;**](OptionListItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateItem

> OptionListItem updateItem(id, itemId, updateOptionListItem)

Update item

### Example

```ts
import {
  Configuration,
  OptionListsApi,
} from '@vulyk/client';
import type { UpdateItemRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OptionListsApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // string
    itemId: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateOptionListItem
    updateOptionListItem: ...,
  } satisfies UpdateItemRequest;

  try {
    const data = await api.updateItem(body);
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
| **id** | `string` |  | [Defaults to `undefined`] |
| **itemId** | `string` |  | [Defaults to `undefined`] |
| **updateOptionListItem** | [UpdateOptionListItem](UpdateOptionListItem.md) |  | |

### Return type

[**OptionListItem**](OptionListItem.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## updateList

> OptionList updateList(id, updateOptionList)

Update list

### Example

```ts
import {
  Configuration,
  OptionListsApi,
} from '@vulyk/client';
import type { UpdateListRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new OptionListsApi(config);

  const body = {
    // string
    id: 38400000-8cf0-11bd-b23e-10b96e4ef00d,
    // UpdateOptionList
    updateOptionList: ...,
  } satisfies UpdateListRequest;

  try {
    const data = await api.updateList(body);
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
| **id** | `string` |  | [Defaults to `undefined`] |
| **updateOptionList** | [UpdateOptionList](UpdateOptionList.md) |  | |

### Return type

[**OptionList**](OptionList.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

