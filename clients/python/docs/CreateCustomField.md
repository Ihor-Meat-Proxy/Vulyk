# CreateCustomField

Legacy create body kept for project-scoped API compatibility.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**default_value** | **object** |  | [optional] 
**entity** | **str** |  | [optional] 
**field_type** | **str** |  | [optional] 
**help_text** | **str** |  | [optional] 
**key** | **str** |  | [optional] 
**name** | **str** |  | 
**option_list_id** | **UUID** |  | [optional] 
**options** | **object** |  | [optional] 
**required** | **bool** |  | [optional] 
**show_in_filters** | **bool** |  | [optional] 
**show_in_list** | **bool** |  | [optional] 
**sort_order** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.create_custom_field import CreateCustomField

# TODO update the JSON string below
json = "{}"
# create an instance of CreateCustomField from a JSON string
create_custom_field_instance = CreateCustomField.from_json(json)
# print the JSON string representation of the object
print(CreateCustomField.to_json())

# convert the object into a dict
create_custom_field_dict = create_custom_field_instance.to_dict()
# create an instance of CreateCustomField from a dict
create_custom_field_from_dict = CreateCustomField.from_dict(create_custom_field_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


