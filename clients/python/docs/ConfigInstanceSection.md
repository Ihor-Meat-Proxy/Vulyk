# ConfigInstanceSection


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**appearance_defaults** | **object** |  | [optional] 
**default_locale** | **str** |  | [optional] 
**default_timezone** | **str** |  | [optional] 
**name** | **str** |  | [optional] 
**registration_mode** | **str** |  | [optional] 
**sso_providers** | [**List[ConfigSsoProvider]**](ConfigSsoProvider.md) |  | 

## Example

```python
from vulyk_client.models.config_instance_section import ConfigInstanceSection

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigInstanceSection from a JSON string
config_instance_section_instance = ConfigInstanceSection.from_json(json)
# print the JSON string representation of the object
print(ConfigInstanceSection.to_json())

# convert the object into a dict
config_instance_section_dict = config_instance_section_instance.to_dict()
# create an instance of ConfigInstanceSection from a dict
config_instance_section_from_dict = ConfigInstanceSection.from_dict(config_instance_section_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


