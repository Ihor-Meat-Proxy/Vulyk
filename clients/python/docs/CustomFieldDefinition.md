# CustomFieldDefinition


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
**required** | **bool** |  | 
**scope** | **str** |  | 
**show_in_filters** | **bool** |  | 
**show_in_list** | **bool** |  | 
**sort_order** | **int** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.custom_field_definition import CustomFieldDefinition

# TODO update the JSON string below
json = "{}"
# create an instance of CustomFieldDefinition from a JSON string
custom_field_definition_instance = CustomFieldDefinition.from_json(json)
# print the JSON string representation of the object
print(CustomFieldDefinition.to_json())

# convert the object into a dict
custom_field_definition_dict = custom_field_definition_instance.to_dict()
# create an instance of CustomFieldDefinition from a dict
custom_field_definition_from_dict = CustomFieldDefinition.from_dict(custom_field_definition_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


