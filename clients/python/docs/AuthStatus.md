# AuthStatus


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**auth_required** | **bool** |  | 
**authenticated** | **bool** |  | 
**bootstrap_available** | **bool** |  | 
**default_locale** | **str** |  | 
**default_theme** | **str** |  | 
**default_timezone** | **str** |  | 
**instance_name** | **str** |  | 
**password_policy** | [**PasswordPolicyPublic**](PasswordPolicyPublic.md) | Shared password policy so the UI never drifts from server-side rules. | 
**registration_mode** | [**RegistrationMode**](RegistrationMode.md) |  | 
**setup_required** | **bool** |  | 
**sso_providers** | [**List[SsoProviderPublic]**](SsoProviderPublic.md) |  | 
**user** | [**UserPublic**](UserPublic.md) |  | [optional] 

## Example

```python
from vulyk_client.models.auth_status import AuthStatus

# TODO update the JSON string below
json = "{}"
# create an instance of AuthStatus from a JSON string
auth_status_instance = AuthStatus.from_json(json)
# print the JSON string representation of the object
print(AuthStatus.to_json())

# convert the object into a dict
auth_status_dict = auth_status_instance.to_dict()
# create an instance of AuthStatus from a dict
auth_status_from_dict = AuthStatus.from_dict(auth_status_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


