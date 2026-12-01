# vulyk_client.AuthApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**auth_status**](AuthApi.md#auth_status) | **GET** /api/v1/auth/status | Auth status
[**bootstrap**](AuthApi.md#bootstrap) | **POST** /api/v1/auth/bootstrap | Bootstrap
[**change_password**](AuthApi.md#change_password) | **POST** /api/v1/auth/change-password | Change password
[**get_role_matrix**](AuthApi.md#get_role_matrix) | **GET** /api/v1/roles/matrix | Get role matrix
[**login**](AuthApi.md#login) | **POST** /api/v1/auth/login | Login
[**logout**](AuthApi.md#logout) | **POST** /api/v1/auth/logout | Logout
[**me**](AuthApi.md#me) | **GET** /api/v1/auth/me | Me
[**register**](AuthApi.md#register) | **POST** /api/v1/auth/register | Register
[**setup_complete**](AuthApi.md#setup_complete) | **POST** /api/v1/setup/complete | Setup complete
[**setup_status**](AuthApi.md#setup_status) | **GET** /api/v1/setup/status | Setup status
[**sso_callback**](AuthApi.md#sso_callback) | **GET** /api/v1/auth/sso/callback | Sso callback
[**sso_providers**](AuthApi.md#sso_providers) | **GET** /api/v1/auth/sso/providers | Sso providers
[**sso_start**](AuthApi.md#sso_start) | **GET** /api/v1/auth/sso/{key}/start | Sso start
[**update_me**](AuthApi.md#update_me) | **PATCH** /api/v1/auth/me | Update me


# **auth_status**
> AuthStatus auth_status()

Auth status

### Example


```python
import vulyk_client
from vulyk_client.models.auth_status import AuthStatus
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
    api_instance = vulyk_client.AuthApi(api_client)

    try:
        # Auth status
        api_response = api_instance.auth_status()
        print("The response of AuthApi->auth_status:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AuthApi->auth_status: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**AuthStatus**](AuthStatus.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Auth configuration and current user |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **bootstrap**
> AuthResponse bootstrap(bootstrap_request)

Bootstrap

### Example


```python
import vulyk_client
from vulyk_client.models.auth_response import AuthResponse
from vulyk_client.models.bootstrap_request import BootstrapRequest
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
    api_instance = vulyk_client.AuthApi(api_client)
    bootstrap_request = vulyk_client.BootstrapRequest() # BootstrapRequest | 

    try:
        # Bootstrap
        api_response = api_instance.bootstrap(bootstrap_request)
        print("The response of AuthApi->bootstrap:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AuthApi->bootstrap: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **bootstrap_request** | [**BootstrapRequest**](BootstrapRequest.md)|  | 

### Return type

[**AuthResponse**](AuthResponse.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | First system admin created |  -  |
**409** | Conflict (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **change_password**
> change_password(change_password_request)

Change password

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.change_password_request import ChangePasswordRequest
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
    api_instance = vulyk_client.AuthApi(api_client)
    change_password_request = vulyk_client.ChangePasswordRequest() # ChangePasswordRequest | 

    try:
        # Change password
        api_instance.change_password(change_password_request)
    except Exception as e:
        print("Exception when calling AuthApi->change_password: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **change_password_request** | [**ChangePasswordRequest**](ChangePasswordRequest.md)|  | 

### Return type

void (empty response body)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: Not defined

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**204** | Password changed |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_role_matrix**
> RoleMatrixResponse get_role_matrix()

Get role matrix

### Example


```python
import vulyk_client
from vulyk_client.models.role_matrix_response import RoleMatrixResponse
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
    api_instance = vulyk_client.AuthApi(api_client)

    try:
        # Get role matrix
        api_response = api_instance.get_role_matrix()
        print("The response of AuthApi->get_role_matrix:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AuthApi->get_role_matrix: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**RoleMatrixResponse**](RoleMatrixResponse.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Role permission matrix |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **login**
> AuthResponse login(login_request)

Login

### Example


```python
import vulyk_client
from vulyk_client.models.auth_response import AuthResponse
from vulyk_client.models.login_request import LoginRequest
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
    api_instance = vulyk_client.AuthApi(api_client)
    login_request = vulyk_client.LoginRequest() # LoginRequest | 

    try:
        # Login
        api_response = api_instance.login(login_request)
        print("The response of AuthApi->login:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AuthApi->login: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **login_request** | [**LoginRequest**](LoginRequest.md)|  | 

### Return type

[**AuthResponse**](AuthResponse.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Logged in |  -  |
**401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **logout**
> logout()

Logout

### Example


```python
import vulyk_client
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
    api_instance = vulyk_client.AuthApi(api_client)

    try:
        # Logout
        api_instance.logout()
    except Exception as e:
        print("Exception when calling AuthApi->logout: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

void (empty response body)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: Not defined

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**204** | Logged out |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **me**
> UserPublic me()

Me

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.user_public import UserPublic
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
    api_instance = vulyk_client.AuthApi(api_client)

    try:
        # Me
        api_response = api_instance.me()
        print("The response of AuthApi->me:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AuthApi->me: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**UserPublic**](UserPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Current user |  -  |
**401** | Unauthorized (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **register**
> AuthResponse register(register_request)

Register

### Example


```python
import vulyk_client
from vulyk_client.models.auth_response import AuthResponse
from vulyk_client.models.register_request import RegisterRequest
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
    api_instance = vulyk_client.AuthApi(api_client)
    register_request = vulyk_client.RegisterRequest() # RegisterRequest | 

    try:
        # Register
        api_response = api_instance.register(register_request)
        print("The response of AuthApi->register:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AuthApi->register: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **register_request** | [**RegisterRequest**](RegisterRequest.md)|  | 

### Return type

[**AuthResponse**](AuthResponse.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json, application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Registered |  -  |
**403** | Forbidden (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **setup_complete**
> setup_complete(complete_setup_request)

Setup complete

### Example


```python
import vulyk_client
from vulyk_client.models.complete_setup_request import CompleteSetupRequest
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
    api_instance = vulyk_client.AuthApi(api_client)
    complete_setup_request = vulyk_client.CompleteSetupRequest() # CompleteSetupRequest | 

    try:
        # Setup complete
        api_instance.setup_complete(complete_setup_request)
    except Exception as e:
        print("Exception when calling AuthApi->setup_complete: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **complete_setup_request** | [**CompleteSetupRequest**](CompleteSetupRequest.md)|  | 

### Return type

void (empty response body)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/problem+json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Setup completed |  -  |
**403** | Forbidden (RFC 9457 problem+json) |  -  |
**409** | Conflict (RFC 9457 problem+json) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **setup_status**
> SetupStatus setup_status()

Setup status

### Example


```python
import vulyk_client
from vulyk_client.models.setup_status import SetupStatus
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
    api_instance = vulyk_client.AuthApi(api_client)

    try:
        # Setup status
        api_response = api_instance.setup_status()
        print("The response of AuthApi->setup_status:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AuthApi->setup_status: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**SetupStatus**](SetupStatus.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Setup wizard status |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **sso_callback**
> sso_callback()

Sso callback

### Example


```python
import vulyk_client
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
    api_instance = vulyk_client.AuthApi(api_client)

    try:
        # Sso callback
        api_instance.sso_callback()
    except Exception as e:
        print("Exception when calling AuthApi->sso_callback: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

void (empty response body)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: Not defined

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**302** | Redirect after SSO login |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **sso_providers**
> List[SsoProviderPublic] sso_providers()

Sso providers

### Example


```python
import vulyk_client
from vulyk_client.models.sso_provider_public import SsoProviderPublic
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
    api_instance = vulyk_client.AuthApi(api_client)

    try:
        # Sso providers
        api_response = api_instance.sso_providers()
        print("The response of AuthApi->sso_providers:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AuthApi->sso_providers: %s\n" % e)
```



### Parameters

This endpoint does not need any parameter.

### Return type

[**List[SsoProviderPublic]**](SsoProviderPublic.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Enabled SSO providers |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **sso_start**
> sso_start(key)

Sso start

### Example


```python
import vulyk_client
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
    api_instance = vulyk_client.AuthApi(api_client)
    key = 'key_example' # str | Provider key

    try:
        # Sso start
        api_instance.sso_start(key)
    except Exception as e:
        print("Exception when calling AuthApi->sso_start: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **key** | **str**| Provider key | 

### Return type

void (empty response body)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: Not defined

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**302** | Redirect to IdP |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **update_me**
> UserPublic update_me(update_me_request)

Update me

### Example

* Bearer (JWT or API token) Authentication (bearer_auth):

```python
import vulyk_client
from vulyk_client.models.update_me_request import UpdateMeRequest
from vulyk_client.models.user_public import UserPublic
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
    api_instance = vulyk_client.AuthApi(api_client)
    update_me_request = vulyk_client.UpdateMeRequest() # UpdateMeRequest | 

    try:
        # Update me
        api_response = api_instance.update_me(update_me_request)
        print("The response of AuthApi->update_me:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AuthApi->update_me: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **update_me_request** | [**UpdateMeRequest**](UpdateMeRequest.md)|  | 

### Return type

[**UserPublic**](UserPublic.md)

### Authorization

[bearer_auth](../README.md#bearer_auth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated profile |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

