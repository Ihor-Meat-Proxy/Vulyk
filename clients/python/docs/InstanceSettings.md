# InstanceSettings


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**allowed_email_domains** | **List[str]** |  | 
**base_url** | **str** |  | 
**ci_allow_private_urls** | **bool** | Admin opt-in: allow plain HTTP and private/LAN/localhost CI destinations. Off by default. Prefer a non-empty [&#x60;Self::ci_url_allowlist&#x60;] in production. (Avoid scheme literals here — OpenAPI is inlined into /api/docs HTML.) | [optional] 
**ci_url_allowlist** | **List[str]** | Optional hosts / CIDRs that may use the private CI opt-in. Empty + opt-in &#x3D; any private/localhost; non-empty &#x3D; only these entries (public HTTPS remotes remain allowed either way). | [optional] 
**default_locale** | **str** |  | 
**default_role** | [**ProjectRole**](ProjectRole.md) |  | 
**default_theme** | **str** | Default appearance theme for users who have not chosen one. | 
**default_timezone** | **str** |  | 
**instance_name** | **str** |  | 
**registration_mode** | [**RegistrationMode**](RegistrationMode.md) |  | 
**setup_completed** | **bool** |  | 

## Example

```python
from vulyk_client.models.instance_settings import InstanceSettings

# TODO update the JSON string below
json = "{}"
# create an instance of InstanceSettings from a JSON string
instance_settings_instance = InstanceSettings.from_json(json)
# print the JSON string representation of the object
print(InstanceSettings.to_json())

# convert the object into a dict
instance_settings_dict = instance_settings_instance.to_dict()
# create an instance of InstanceSettings from a dict
instance_settings_from_dict = InstanceSettings.from_dict(instance_settings_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


