# vulyk_client.AdminApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**apply_rollback**](AdminApi.md#apply_rollback) | **POST** /api/v1/admin/updates/rollback | Apply rollback
[**apply_update**](AdminApi.md#apply_update) | **POST** /api/v1/admin/updates/apply | Apply update
[**check_updates**](AdminApi.md#check_updates) | **POST** /api/v1/admin/updates/check | Check updates
[**create_integration_admin_integrations**](AdminApi.md#create_integration_admin_integrations) | **POST** /api/v1/admin/integrations | Create integration
[**create_invite**](AdminApi.md#create_invite) | **POST** /api/v1/admin/invites | Create invite
[**delete_integration_admin_integrations**](AdminApi.md#delete_integration_admin_integrations) | **DELETE** /api/v1/admin/integrations/{id} | Delete integration
[**delete_sample_data**](AdminApi.md#delete_sample_data) | **DELETE** /api/v1/admin/sample-data | Delete sample data
[**download_version_backup**](AdminApi.md#download_version_backup) | **GET** /api/v1/admin/updates/version-backups/{backup_id}/download | Download version backup
[**get_job_admin_updates_jobs**](AdminApi.md#get_job_admin_updates_jobs) | **GET** /api/v1/admin/updates/jobs/{job_id} | Get job
[**get_prefs**](AdminApi.md#get_prefs) | **GET** /api/v1/admin/updates/preferences | Get prefs
[**get_sample_data**](AdminApi.md#get_sample_data) | **GET** /api/v1/admin/sample-data | Get sample data
[**get_settings**](AdminApi.md#get_settings) | **GET** /api/v1/admin/settings | Get settings
[**get_updates**](AdminApi.md#get_updates) | **GET** /api/v1/admin/updates | Get updates
[**list_audit_events**](AdminApi.md#list_audit_events) | **GET** /api/v1/admin/audit-events | List audit events
[**list_integrations_admin_integrations**](AdminApi.md#list_integrations_admin_integrations) | **GET** /api/v1/admin/integrations | List integrations
[**list_invites**](AdminApi.md#list_invites) | **GET** /api/v1/admin/invites | List invites
[**list_jobs**](AdminApi.md#list_jobs) | **GET** /api/v1/admin/updates/jobs | List jobs
[**list_providers**](AdminApi.md#list_providers) | **GET** /api/v1/admin/sso/providers | List providers
[**list_version_backups**](AdminApi.md#list_version_backups) | **GET** /api/v1/admin/updates/version-backups | List version backups
[**patch_provider**](AdminApi.md#patch_provider) | **PATCH** /api/v1/admin/sso/providers/{id} | PATCH is retained as a compatibility alias and is documented separately so the OpenAPI contract exactly matches the Axum method table.
[**put_prefs**](AdminApi.md#put_prefs) | **PUT** /api/v1/admin/updates/preferences | Put prefs
[**put_settings**](AdminApi.md#put_settings) | **PUT** /api/v1/admin/settings | Put settings
[**reseed_sample_data**](AdminApi.md#reseed_sample_data) | **POST** /api/v1/admin/sample-data/reseed | Reseed sample data
[**revoke_invite**](AdminApi.md#revoke_invite) | **DELETE** /api/v1/admin/invites/{id} | Revoke invite
[**update_provider**](AdminApi.md#update_provider) | **PUT** /api/v1/admin/sso/providers/{id} | Update provider


# **apply_rollback**
> ApplyUpdateResponse apply_rollback(apply_rollback_request)

Apply rollback

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.apply_rollback_request import ApplyRollbackRequest
from vulyk_client.models.apply_update_response import ApplyUpdateResponse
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
    api_instance = vulyk_client.AdminApi(api_client)
    apply_rollback_request = vulyk_client.ApplyRollbackRequest() # ApplyRollbackRequest | 

    try:
        # Apply rollback
        api_response = api_instance.apply_rollback(apply_rollback_request)
        print("The response of AdminApi->apply_rollback:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->apply_rollback: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **apply_rollback_request** | [**ApplyRollbackRequest**](ApplyRollbackRequest.md)|  | 

### Return type

[**ApplyUpdateResponse**](ApplyUpdateResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**202** | Response |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **apply_update**
> ApplyUpdateResponse apply_update(apply_update_request)

Apply update

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.apply_update_request import ApplyUpdateRequest
from vulyk_client.models.apply_update_response import ApplyUpdateResponse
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
    api_instance = vulyk_client.AdminApi(api_client)
    apply_update_request = vulyk_client.ApplyUpdateRequest() # ApplyUpdateRequest | 

    try:
        # Apply update
        api_response = api_instance.apply_update(apply_update_request)
        print("The response of AdminApi->apply_update:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->apply_update: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **apply_update_request** | [**ApplyUpdateRequest**](ApplyUpdateRequest.md)|  | 

### Return type

[**ApplyUpdateResponse**](ApplyUpdateResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**202** | Response |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **check_updates**
> UpdatesStatus check_updates(force=force)

Check updates

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.updates_status import UpdatesStatus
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
    api_instance = vulyk_client.AdminApi(api_client)
    force = True # bool | Bypass auto-check backoff (optional)

    try:
        # Check updates
        api_response = api_instance.check_updates(force=force)
        print("The response of AdminApi->check_updates:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->check_updates: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **force** | **bool**| Bypass auto-check backoff | [optional] 

### Return type

[**UpdatesStatus**](UpdatesStatus.md)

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

# **create_integration_admin_integrations**
> IntegrationSetting create_integration_admin_integrations(upsert_integration_setting)

Create integration

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.integration_setting import IntegrationSetting
from vulyk_client.models.upsert_integration_setting import UpsertIntegrationSetting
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
    api_instance = vulyk_client.AdminApi(api_client)
    upsert_integration_setting = vulyk_client.UpsertIntegrationSetting() # UpsertIntegrationSetting | 

    try:
        # Create integration
        api_response = api_instance.create_integration_admin_integrations(upsert_integration_setting)
        print("The response of AdminApi->create_integration_admin_integrations:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->create_integration_admin_integrations: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **upsert_integration_setting** | [**UpsertIntegrationSetting**](UpsertIntegrationSetting.md)|  | 

### Return type

[**IntegrationSetting**](IntegrationSetting.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Created integration setting |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **create_invite**
> CreateInviteResponse create_invite(create_invite_request)

Create invite

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.create_invite_request import CreateInviteRequest
from vulyk_client.models.create_invite_response import CreateInviteResponse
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
    api_instance = vulyk_client.AdminApi(api_client)
    create_invite_request = vulyk_client.CreateInviteRequest() # CreateInviteRequest | 

    try:
        # Create invite
        api_response = api_instance.create_invite(create_invite_request)
        print("The response of AdminApi->create_invite:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->create_invite: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **create_invite_request** | [**CreateInviteRequest**](CreateInviteRequest.md)|  | 

### Return type

[**CreateInviteResponse**](CreateInviteResponse.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Created invite (token shown once) |  -  |
**403** | Forbidden (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **delete_integration_admin_integrations**
> delete_integration_admin_integrations(id)

Delete integration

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
    api_instance = vulyk_client.AdminApi(api_client)
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Integration setting id

    try:
        # Delete integration
        api_instance.delete_integration_admin_integrations(id)
    except Exception as e:
        print("Exception when calling AdminApi->delete_integration_admin_integrations: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **UUID**| Integration setting id | 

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

# **delete_sample_data**
> SampleDataSummary delete_sample_data()

Delete sample data

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.sample_data_summary import SampleDataSummary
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
    api_instance = vulyk_client.AdminApi(api_client)

    try:
        # Delete sample data
        api_response = api_instance.delete_sample_data()
        print("The response of AdminApi->delete_sample_data:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->delete_sample_data: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**SampleDataSummary**](SampleDataSummary.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Sample data removed |  -  |
**401** | Unauthorized (RFC 9457 problem+json) |  -  |
**403** | Forbidden (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **download_version_backup**
> download_version_backup(backup_id)

Download version backup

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
    api_instance = vulyk_client.AdminApi(api_client)
    backup_id = 'backup_id_example' # str | 

    try:
        # Download version backup
        api_instance.download_version_backup(backup_id)
    except Exception as e:
        print("Exception when calling AdminApi->download_version_backup: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **backup_id** | **str**|  | 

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
**200** | gzip tarball of the version backup bundle |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_job_admin_updates_jobs**
> UpdateJobPublic get_job_admin_updates_jobs(job_id)

Get job

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.update_job_public import UpdateJobPublic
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
    api_instance = vulyk_client.AdminApi(api_client)
    job_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | 

    try:
        # Get job
        api_response = api_instance.get_job_admin_updates_jobs(job_id)
        print("The response of AdminApi->get_job_admin_updates_jobs:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->get_job_admin_updates_jobs: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **job_id** | **UUID**|  | 

### Return type

[**UpdateJobPublic**](UpdateJobPublic.md)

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

# **get_prefs**
> UpdatesPreferences get_prefs()

Get prefs

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.updates_preferences import UpdatesPreferences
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
    api_instance = vulyk_client.AdminApi(api_client)

    try:
        # Get prefs
        api_response = api_instance.get_prefs()
        print("The response of AdminApi->get_prefs:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->get_prefs: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**UpdatesPreferences**](UpdatesPreferences.md)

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

# **get_sample_data**
> SampleDataStatus get_sample_data()

Get sample data

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.sample_data_status import SampleDataStatus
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
    api_instance = vulyk_client.AdminApi(api_client)

    try:
        # Get sample data
        api_response = api_instance.get_sample_data()
        print("The response of AdminApi->get_sample_data:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->get_sample_data: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**SampleDataStatus**](SampleDataStatus.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Sample data status |  -  |
**401** | Unauthorized (RFC 9457 problem+json) |  -  |
**403** | Forbidden (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_settings**
> InstanceSettings get_settings()

Get settings

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.instance_settings import InstanceSettings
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
    api_instance = vulyk_client.AdminApi(api_client)

    try:
        # Get settings
        api_response = api_instance.get_settings()
        print("The response of AdminApi->get_settings:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->get_settings: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**InstanceSettings**](InstanceSettings.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Instance settings |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_updates**
> UpdatesStatus get_updates()

Get updates

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.updates_status import UpdatesStatus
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
    api_instance = vulyk_client.AdminApi(api_client)

    try:
        # Get updates
        api_response = api_instance.get_updates()
        print("The response of AdminApi->get_updates:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->get_updates: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**UpdatesStatus**](UpdatesStatus.md)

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

# **list_audit_events**
> PageAuditEvent list_audit_events(action=action, actor_user_id=actor_user_id, resource_type=resource_type, resource_id=resource_id, since=since, until=until, var_from=var_from, to=to, limit=limit, offset=offset)

List audit events

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.page_audit_event import PageAuditEvent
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
    api_instance = vulyk_client.AdminApi(api_client)
    action = 'action_example' # str | Exact action match (e.g. `instance.rollback`, `user.create`). (optional)
    actor_user_id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Filter by acting user id. (optional)
    resource_type = 'resource_type_example' # str | Filter by resource_type (exact). (optional)
    resource_id = 'resource_id_example' # str | Filter by resource_id (exact; typically used with resource_type). (optional)
    since = '2013-10-20T19:20:30+01:00' # datetime | Inclusive lower bound on `created_at` (alias: `from`). (optional)
    until = '2013-10-20T19:20:30+01:00' # datetime | Inclusive upper bound on `created_at` (alias: `to`). (optional)
    var_from = '2013-10-20T19:20:30+01:00' # datetime | Alias for `since`. (optional)
    to = '2013-10-20T19:20:30+01:00' # datetime | Alias for `until`. (optional)
    limit = 56 # int | Max rows (default 50, max 500). (optional)
    offset = 56 # int | Rows to skip (default 0). (optional)

    try:
        # List audit events
        api_response = api_instance.list_audit_events(action=action, actor_user_id=actor_user_id, resource_type=resource_type, resource_id=resource_id, since=since, until=until, var_from=var_from, to=to, limit=limit, offset=offset)
        print("The response of AdminApi->list_audit_events:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->list_audit_events: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **action** | **str**| Exact action match (e.g. &#x60;instance.rollback&#x60;, &#x60;user.create&#x60;). | [optional] 
 **actor_user_id** | **UUID**| Filter by acting user id. | [optional] 
 **resource_type** | **str**| Filter by resource_type (exact). | [optional] 
 **resource_id** | **str**| Filter by resource_id (exact; typically used with resource_type). | [optional] 
 **since** | **datetime**| Inclusive lower bound on &#x60;created_at&#x60; (alias: &#x60;from&#x60;). | [optional] 
 **until** | **datetime**| Inclusive upper bound on &#x60;created_at&#x60; (alias: &#x60;to&#x60;). | [optional] 
 **var_from** | **datetime**| Alias for &#x60;since&#x60;. | [optional] 
 **to** | **datetime**| Alias for &#x60;until&#x60;. | [optional] 
 **limit** | **int**| Max rows (default 50, max 500). | [optional] 
 **offset** | **int**| Rows to skip (default 0). | [optional] 

### Return type

[**PageAuditEvent**](PageAuditEvent.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Paginated audit events (newest first) |  -  |
**401** | Unauthorized (RFC 9457 problem+json) |  -  |
**403** | Forbidden (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_integrations_admin_integrations**
> List[IntegrationSetting] list_integrations_admin_integrations()

List integrations

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.integration_setting import IntegrationSetting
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
    api_instance = vulyk_client.AdminApi(api_client)

    try:
        # List integrations
        api_response = api_instance.list_integrations_admin_integrations()
        print("The response of AdminApi->list_integrations_admin_integrations:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->list_integrations_admin_integrations: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**List[IntegrationSetting]**](IntegrationSetting.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Integration settings placeholders |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_invites**
> List[InvitePublic] list_invites(status=status)

List invites

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.invite_public import InvitePublic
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
    api_instance = vulyk_client.AdminApi(api_client)
    status = 'status_example' # str | pending (default) | accepted | all (optional)

    try:
        # List invites
        api_response = api_instance.list_invites(status=status)
        print("The response of AdminApi->list_invites:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->list_invites: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **status** | **str**| pending (default) | accepted | all | [optional] 

### Return type

[**List[InvitePublic]**](InvitePublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Invites |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_jobs**
> UpdateJobList list_jobs()

List jobs

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.update_job_list import UpdateJobList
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
    api_instance = vulyk_client.AdminApi(api_client)

    try:
        # List jobs
        api_response = api_instance.list_jobs()
        print("The response of AdminApi->list_jobs:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->list_jobs: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**UpdateJobList**](UpdateJobList.md)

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

# **list_providers**
> List[SsoProviderAdmin] list_providers()

List providers

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.sso_provider_admin import SsoProviderAdmin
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
    api_instance = vulyk_client.AdminApi(api_client)

    try:
        # List providers
        api_response = api_instance.list_providers()
        print("The response of AdminApi->list_providers:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->list_providers: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**List[SsoProviderAdmin]**](SsoProviderAdmin.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | SSO providers |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_version_backups**
> VersionBackupList list_version_backups()

List version backups

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.version_backup_list import VersionBackupList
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
    api_instance = vulyk_client.AdminApi(api_client)

    try:
        # List version backups
        api_response = api_instance.list_version_backups()
        print("The response of AdminApi->list_version_backups:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->list_version_backups: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**VersionBackupList**](VersionBackupList.md)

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

# **patch_provider**
> SsoProviderAdmin patch_provider(id, update_sso_provider_request)

PATCH is retained as a compatibility alias and is documented separately so the OpenAPI contract exactly matches the Axum method table.

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.sso_provider_admin import SsoProviderAdmin
from vulyk_client.models.update_sso_provider_request import UpdateSsoProviderRequest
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
    api_instance = vulyk_client.AdminApi(api_client)
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Provider id
    update_sso_provider_request = vulyk_client.UpdateSsoProviderRequest() # UpdateSsoProviderRequest | 

    try:
        # PATCH is retained as a compatibility alias and is documented separately so the OpenAPI contract exactly matches the Axum method table.
        api_response = api_instance.patch_provider(id, update_sso_provider_request)
        print("The response of AdminApi->patch_provider:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->patch_provider: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **UUID**| Provider id | 
 **update_sso_provider_request** | [**UpdateSsoProviderRequest**](UpdateSsoProviderRequest.md)|  | 

### Return type

[**SsoProviderAdmin**](SsoProviderAdmin.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated provider |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **put_prefs**
> UpdatesPreferences put_prefs(update_preferences_request)

Put prefs

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.update_preferences_request import UpdatePreferencesRequest
from vulyk_client.models.updates_preferences import UpdatesPreferences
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
    api_instance = vulyk_client.AdminApi(api_client)
    update_preferences_request = vulyk_client.UpdatePreferencesRequest() # UpdatePreferencesRequest | 

    try:
        # Put prefs
        api_response = api_instance.put_prefs(update_preferences_request)
        print("The response of AdminApi->put_prefs:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->put_prefs: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **update_preferences_request** | [**UpdatePreferencesRequest**](UpdatePreferencesRequest.md)|  | 

### Return type

[**UpdatesPreferences**](UpdatesPreferences.md)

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

# **put_settings**
> InstanceSettings put_settings(update_instance_settings)

Put settings

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.instance_settings import InstanceSettings
from vulyk_client.models.update_instance_settings import UpdateInstanceSettings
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
    api_instance = vulyk_client.AdminApi(api_client)
    update_instance_settings = vulyk_client.UpdateInstanceSettings() # UpdateInstanceSettings | 

    try:
        # Put settings
        api_response = api_instance.put_settings(update_instance_settings)
        print("The response of AdminApi->put_settings:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->put_settings: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **update_instance_settings** | [**UpdateInstanceSettings**](UpdateInstanceSettings.md)|  | 

### Return type

[**InstanceSettings**](InstanceSettings.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated settings |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **reseed_sample_data**
> SampleDataStatus reseed_sample_data(reseed_sample_data_request)

Reseed sample data

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.reseed_sample_data_request import ReseedSampleDataRequest
from vulyk_client.models.sample_data_status import SampleDataStatus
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
    api_instance = vulyk_client.AdminApi(api_client)
    reseed_sample_data_request = vulyk_client.ReseedSampleDataRequest() # ReseedSampleDataRequest | 

    try:
        # Reseed sample data
        api_response = api_instance.reseed_sample_data(reseed_sample_data_request)
        print("The response of AdminApi->reseed_sample_data:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->reseed_sample_data: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **reseed_sample_data_request** | [**ReseedSampleDataRequest**](ReseedSampleDataRequest.md)|  | 

### Return type

[**SampleDataStatus**](SampleDataStatus.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Sample data seeded |  -  |
**401** | Unauthorized (RFC 9457 problem+json) |  -  |
**403** | Forbidden (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **revoke_invite**
> revoke_invite(id)

Revoke invite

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
    api_instance = vulyk_client.AdminApi(api_client)
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Invite id

    try:
        # Revoke invite
        api_instance.revoke_invite(id)
    except Exception as e:
        print("Exception when calling AdminApi->revoke_invite: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **UUID**| Invite id | 

### Return type

void (empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**204** | Revoked |  -  |
**403** | Forbidden (RFC 9457 problem+json) |  -  |
**404** | Not found (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **update_provider**
> SsoProviderAdmin update_provider(id, update_sso_provider_request)

Update provider

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.sso_provider_admin import SsoProviderAdmin
from vulyk_client.models.update_sso_provider_request import UpdateSsoProviderRequest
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
    api_instance = vulyk_client.AdminApi(api_client)
    id = UUID('38400000-8cf0-11bd-b23e-10b96e4ef00d') # UUID | Provider id
    update_sso_provider_request = vulyk_client.UpdateSsoProviderRequest() # UpdateSsoProviderRequest | 

    try:
        # Update provider
        api_response = api_instance.update_provider(id, update_sso_provider_request)
        print("The response of AdminApi->update_provider:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminApi->update_provider: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **id** | **UUID**| Provider id | 
 **update_sso_provider_request** | [**UpdateSsoProviderRequest**](UpdateSsoProviderRequest.md)|  | 

### Return type

[**SsoProviderAdmin**](SsoProviderAdmin.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated provider |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

