# ConfigCustomField


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | 
**default_value** | **object** |  | 
**entity** | **str** |  | 
**field_type** | **str** |  | 
**help_text** | **str** |  | 
**key** | **str** |  | 
**name** | **str** |  | 
**option_list_key** | **str** |  | [optional] 
**project_keys** | **List[str]** |  | [optional] 
**required** | **bool** |  | 
**scope** | **str** |  | 
**show_in_filters** | **bool** |  | 
**show_in_list** | **bool** |  | 
**sort_order** | **int** |  | 

## Example

```python
from vulyk_client.models.config_custom_field import ConfigCustomField

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigCustomField from a JSON string
config_custom_field_instance = ConfigCustomField.from_json(json)
# print the JSON string representation of the object
print(ConfigCustomField.to_json())

# convert the object into a dict
config_custom_field_dict = config_custom_field_instance.to_dict()
# create an instance of ConfigCustomField from a dict
config_custom_field_from_dict = ConfigCustomField.from_dict(config_custom_field_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


