# CustomField

Project-resolved field (effective required/default after overrides).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | 
**created_at** | **datetime** |  | 
**default_value** | **object** |  | 
**entity** | **str** |  | 
**field_type** | **str** |  | 
**help_text** | **str** |  | 
**id** | **UUID** |  | 
**key** | **str** |  | 
**name** | **str** |  | 
**option_list_id** | **UUID** |  | [optional] 
**options** | **object** | Legacy alias: options array derived from option list items when present. | 
**project_id** | **UUID** |  | 
**required** | **bool** |  | 
**scope** | **str** |  | 
**show_in_filters** | **bool** |  | 
**show_in_list** | **bool** |  | 
**sort_order** | **int** |  | 

## Example

```python
from vulyk_client.models.custom_field import CustomField

# TODO update the JSON string below
json = "{}"
# create an instance of CustomField from a JSON string
custom_field_instance = CustomField.from_json(json)
# print the JSON string representation of the object
print(CustomField.to_json())

# convert the object into a dict
custom_field_dict = custom_field_instance.to_dict()
# create an instance of CustomField from a dict
custom_field_from_dict = CustomField.from_dict(custom_field_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


