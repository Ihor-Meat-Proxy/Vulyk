# UpdateCustomFieldDefinition


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**acknowledge_hide_values** | **bool** | When true, scope/project changes hide fields but keep stored values. | [optional] 
**active** | **bool** |  | [optional] 
**default_value** | **object** |  | [optional] 
**entity** | **str** |  | [optional] 
**field_type** | **str** |  | [optional] 
**help_text** | **str** |  | [optional] 
**key** | **str** |  | [optional] 
**name** | **str** |  | [optional] 
**option_list_id** | **UUID** |  | [optional] 
**project_ids** | **List[UUID]** |  | [optional] 
**required** | **bool** |  | [optional] 
**scope** | **str** |  | [optional] 
**show_in_filters** | **bool** |  | [optional] 
**show_in_list** | **bool** |  | [optional] 
**sort_order** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.update_custom_field_definition import UpdateCustomFieldDefinition

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateCustomFieldDefinition from a JSON string
update_custom_field_definition_instance = UpdateCustomFieldDefinition.from_json(json)
# print the JSON string representation of the object
print(UpdateCustomFieldDefinition.to_json())

# convert the object into a dict
update_custom_field_definition_dict = update_custom_field_definition_instance.to_dict()
# create an instance of UpdateCustomFieldDefinition from a dict
update_custom_field_definition_from_dict = UpdateCustomFieldDefinition.from_dict(update_custom_field_definition_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


