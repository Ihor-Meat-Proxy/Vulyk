# CustomFieldsApi

All URIs are relative to *http://localhost*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**addFieldToProject**](CustomFieldsApi.md#addFieldToProject) | **POST** /api/v1/projects/{project_id}/custom-fields/{field_id}/add | Add field to project |
| [**adminCreateField**](CustomFieldsApi.md#adminCreateField) | **POST** /api/v1/admin/custom-fields | Admin create field |
| [**adminDeleteField**](CustomFieldsApi.md#adminDeleteField) | **DELETE** /api/v1/admin/custom-fields/{field_id} | Admin delete field |
| [**adminGetField**](CustomFieldsApi.md#adminGetField) | **GET** /api/v1/admin/custom-fields/{field_id} | Admin get field |
| [**adminListFields**](CustomFieldsApi.md#adminListFields) | **GET** /api/v1/admin/custom-fields | Admin list fields |
| [**adminUpdateField**](CustomFieldsApi.md#adminUpdateField) | **PUT** /api/v1/admin/custom-fields/{field_id} | Admin update field |
| [**createFieldCompat**](CustomFieldsApi.md#createFieldCompat) | **POST** /api/v1/projects/{project_id}/custom-fields | Create field compat |
| [**deleteFieldCompat**](CustomFieldsApi.md#deleteFieldCompat) | **DELETE** /api/v1/projects/{project_id}/custom-fields/{field_id} | Delete field compat |
| [**getField**](CustomFieldsApi.md#getField) | **GET** /api/v1/projects/{project_id}/custom-fields/{field_id} | Get field |
| [**listAvailable**](CustomFieldsApi.md#listAvailable) | **GET** /api/v1/projects/{project_id}/custom-fields/available | List available |
| [**listFields**](CustomFieldsApi.md#listFields) | **GET** /api/v1/projects/{project_id}/custom-fields | List fields |
| [**updateFieldCompat**](CustomFieldsApi.md#updateFieldCompat) | **PUT** /api/v1/projects/{project_id}/custom-fields/{field_id} | Update field compat |
| [**upsertOverride**](CustomFieldsApi.md#upsertOverride) | **PUT** /api/v1/projects/{project_id}/custom-fields/{field_id}/override | Upsert override |


<a id="addFieldToProject"></a>
# **addFieldToProject**
> CustomField addFieldToProject(projectId, fieldId, addFieldToProject)

Add field to project

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CustomFieldsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CustomFieldsApi apiInstance = new CustomFieldsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID fieldId = UUID.randomUUID(); // UUID | 
    AddFieldToProject addFieldToProject = new AddFieldToProject(); // AddFieldToProject | 
    try {
      CustomField result = apiInstance.addFieldToProject(projectId, fieldId, addFieldToProject);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CustomFieldsApi#addFieldToProject");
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
| **projectId** | **UUID**|  | |
| **fieldId** | **UUID**|  | |
| **addFieldToProject** | [**AddFieldToProject**](AddFieldToProject.md)|  | |

### Return type

[**CustomField**](CustomField.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="adminCreateField"></a>
# **adminCreateField**
> CustomFieldDefinitionDetail adminCreateField(createCustomFieldDefinition)

Admin create field

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CustomFieldsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CustomFieldsApi apiInstance = new CustomFieldsApi(defaultClient);
    CreateCustomFieldDefinition createCustomFieldDefinition = new CreateCustomFieldDefinition(); // CreateCustomFieldDefinition | 
    try {
      CustomFieldDefinitionDetail result = apiInstance.adminCreateField(createCustomFieldDefinition);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CustomFieldsApi#adminCreateField");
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
| **createCustomFieldDefinition** | [**CreateCustomFieldDefinition**](CreateCustomFieldDefinition.md)|  | |

### Return type

[**CustomFieldDefinitionDetail**](CustomFieldDefinitionDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="adminDeleteField"></a>
# **adminDeleteField**
> adminDeleteField(fieldId)

Admin delete field

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CustomFieldsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CustomFieldsApi apiInstance = new CustomFieldsApi(defaultClient);
    UUID fieldId = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.adminDeleteField(fieldId);
    } catch (ApiException e) {
      System.err.println("Exception when calling CustomFieldsApi#adminDeleteField");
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
| **fieldId** | **UUID**|  | |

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

<a id="adminGetField"></a>
# **adminGetField**
> CustomFieldDefinitionDetail adminGetField(fieldId)

Admin get field

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CustomFieldsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CustomFieldsApi apiInstance = new CustomFieldsApi(defaultClient);
    UUID fieldId = UUID.randomUUID(); // UUID | 
    try {
      CustomFieldDefinitionDetail result = apiInstance.adminGetField(fieldId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CustomFieldsApi#adminGetField");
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
| **fieldId** | **UUID**|  | |

### Return type

[**CustomFieldDefinitionDetail**](CustomFieldDefinitionDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="adminListFields"></a>
# **adminListFields**
> List&lt;CustomFieldDefinitionDetail&gt; adminListFields()

Admin list fields

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CustomFieldsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CustomFieldsApi apiInstance = new CustomFieldsApi(defaultClient);
    try {
      List<CustomFieldDefinitionDetail> result = apiInstance.adminListFields();
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CustomFieldsApi#adminListFields");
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

[**List&lt;CustomFieldDefinitionDetail&gt;**](CustomFieldDefinitionDetail.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="adminUpdateField"></a>
# **adminUpdateField**
> UpdateFieldResponse adminUpdateField(fieldId, updateCustomFieldDefinition)

Admin update field

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CustomFieldsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CustomFieldsApi apiInstance = new CustomFieldsApi(defaultClient);
    UUID fieldId = UUID.randomUUID(); // UUID | 
    UpdateCustomFieldDefinition updateCustomFieldDefinition = new UpdateCustomFieldDefinition(); // UpdateCustomFieldDefinition | 
    try {
      UpdateFieldResponse result = apiInstance.adminUpdateField(fieldId, updateCustomFieldDefinition);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CustomFieldsApi#adminUpdateField");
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
| **fieldId** | **UUID**|  | |
| **updateCustomFieldDefinition** | [**UpdateCustomFieldDefinition**](UpdateCustomFieldDefinition.md)|  | |

### Return type

[**UpdateFieldResponse**](UpdateFieldResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="createFieldCompat"></a>
# **createFieldCompat**
> CustomField createFieldCompat(projectId, createCustomField)

Create field compat

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CustomFieldsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CustomFieldsApi apiInstance = new CustomFieldsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    CreateCustomField createCustomField = new CreateCustomField(); // CreateCustomField | 
    try {
      CustomField result = apiInstance.createFieldCompat(projectId, createCustomField);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CustomFieldsApi#createFieldCompat");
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
| **projectId** | **UUID**|  | |
| **createCustomField** | [**CreateCustomField**](CreateCustomField.md)|  | |

### Return type

[**CustomField**](CustomField.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Created (selected scope on this project) |  -  |

<a id="deleteFieldCompat"></a>
# **deleteFieldCompat**
> deleteFieldCompat(projectId, fieldId)

Delete field compat

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CustomFieldsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CustomFieldsApi apiInstance = new CustomFieldsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID fieldId = UUID.randomUUID(); // UUID | 
    try {
      apiInstance.deleteFieldCompat(projectId, fieldId);
    } catch (ApiException e) {
      System.err.println("Exception when calling CustomFieldsApi#deleteFieldCompat");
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
| **projectId** | **UUID**|  | |
| **fieldId** | **UUID**|  | |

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
| **200** | Hidden from project or deactivated |  -  |

<a id="getField"></a>
# **getField**
> CustomField getField(projectId, fieldId)

Get field

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CustomFieldsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CustomFieldsApi apiInstance = new CustomFieldsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID fieldId = UUID.randomUUID(); // UUID | 
    try {
      CustomField result = apiInstance.getField(projectId, fieldId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CustomFieldsApi#getField");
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
| **projectId** | **UUID**|  | |
| **fieldId** | **UUID**|  | |

### Return type

[**CustomField**](CustomField.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Field |  -  |

<a id="listAvailable"></a>
# **listAvailable**
> List&lt;CustomFieldDefinition&gt; listAvailable(projectId)

List available

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CustomFieldsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CustomFieldsApi apiInstance = new CustomFieldsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    try {
      List<CustomFieldDefinition> result = apiInstance.listAvailable(projectId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CustomFieldsApi#listAvailable");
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
| **projectId** | **UUID**|  | |

### Return type

[**List&lt;CustomFieldDefinition&gt;**](CustomFieldDefinition.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

<a id="listFields"></a>
# **listFields**
> List&lt;CustomField&gt; listFields(projectId, entity)

List fields

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CustomFieldsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CustomFieldsApi apiInstance = new CustomFieldsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    String entity = "entity_example"; // String | test_case | requirement
    try {
      List<CustomField> result = apiInstance.listFields(projectId, entity);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CustomFieldsApi#listFields");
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
| **projectId** | **UUID**|  | |
| **entity** | **String**| test_case | requirement | [optional] |

### Return type

[**List&lt;CustomField&gt;**](CustomField.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Custom fields |  -  |

<a id="updateFieldCompat"></a>
# **updateFieldCompat**
> CustomField updateFieldCompat(projectId, fieldId, updateCustomField)

Update field compat

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CustomFieldsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CustomFieldsApi apiInstance = new CustomFieldsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID fieldId = UUID.randomUUID(); // UUID | 
    UpdateCustomField updateCustomField = new UpdateCustomField(); // UpdateCustomField | 
    try {
      CustomField result = apiInstance.updateFieldCompat(projectId, fieldId, updateCustomField);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CustomFieldsApi#updateFieldCompat");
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
| **projectId** | **UUID**|  | |
| **fieldId** | **UUID**|  | |
| **updateCustomField** | [**UpdateCustomField**](UpdateCustomField.md)|  | |

### Return type

[**CustomField**](CustomField.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated |  -  |

<a id="upsertOverride"></a>
# **upsertOverride**
> CustomFieldProjectOverride upsertOverride(projectId, fieldId, upsertProjectFieldOverride)

Upsert override

### Example
```java
// Import classes:
import io.github.vulyk.client.ApiClient;
import io.github.vulyk.client.ApiException;
import io.github.vulyk.client.Configuration;
import io.github.vulyk.client.auth.*;
import io.github.vulyk.client.models.*;
import io.github.vulyk.client.api.CustomFieldsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("http://localhost");
    
    // Configure HTTP bearer authorization: bearer_auth
    HttpBearerAuth bearer_auth = (HttpBearerAuth) defaultClient.getAuthentication("bearer_auth");
    bearer_auth.setBearerToken("<VULYK_API_TOKEN>");

    CustomFieldsApi apiInstance = new CustomFieldsApi(defaultClient);
    UUID projectId = UUID.randomUUID(); // UUID | 
    UUID fieldId = UUID.randomUUID(); // UUID | 
    UpsertProjectFieldOverride upsertProjectFieldOverride = new UpsertProjectFieldOverride(); // UpsertProjectFieldOverride | 
    try {
      CustomFieldProjectOverride result = apiInstance.upsertOverride(projectId, fieldId, upsertProjectFieldOverride);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling CustomFieldsApi#upsertOverride");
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
| **projectId** | **UUID**|  | |
| **fieldId** | **UUID**|  | |
| **upsertProjectFieldOverride** | [**UpsertProjectFieldOverride**](UpsertProjectFieldOverride.md)|  | |

### Return type

[**CustomFieldProjectOverride**](CustomFieldProjectOverride.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OK |  -  |

