# UpdateInstanceSettings


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**allowed_email_domains** | **List[str]** |  | [optional] 
**base_url** | **str** |  | [optional] 
**ci_allow_private_urls** | **bool** |  | [optional] 
**ci_url_allowlist** | **List[str]** |  | [optional] 
**default_locale** | **str** |  | [optional] 
**default_role** | [**ProjectRole**](ProjectRole.md) |  | [optional] 
**default_theme** | **str** |  | [optional] 
**default_timezone** | **str** |  | [optional] 
**instance_name** | **str** |  | [optional] 
**registration_mode** | [**RegistrationMode**](RegistrationMode.md) |  | [optional] 

## Example

```python
from vulyk_client.models.update_instance_settings import UpdateInstanceSettings

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateInstanceSettings from a JSON string
update_instance_settings_instance = UpdateInstanceSettings.from_json(json)
# print the JSON string representation of the object
print(UpdateInstanceSettings.to_json())

# convert the object into a dict
update_instance_settings_dict = update_instance_settings_instance.to_dict()
# create an instance of UpdateInstanceSettings from a dict
update_instance_settings_from_dict = UpdateInstanceSettings.from_dict(update_instance_settings_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


