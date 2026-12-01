# CreateCustomFieldDefinition


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | [optional] 
**default_value** | **object** |  | [optional] 
**entity** | **str** |  | [optional] 
**field_type** | **str** |  | 
**help_text** | **str** |  | [optional] 
**key** | **str** |  | 
**name** | **str** |  | 
**option_list_id** | **UUID** |  | [optional] 
**project_ids** | **List[UUID]** | Required when scope &#x3D; selected; ignored when scope &#x3D; all. | [optional] 
**required** | **bool** |  | [optional] 
**scope** | **str** |  | [optional] 
**show_in_filters** | **bool** |  | [optional] 
**show_in_list** | **bool** |  | [optional] 
**sort_order** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.create_custom_field_definition import CreateCustomFieldDefinition

# TODO update the JSON string below
json = "{}"
# create an instance of CreateCustomFieldDefinition from a JSON string
create_custom_field_definition_instance = CreateCustomFieldDefinition.from_json(json)
# print the JSON string representation of the object
print(CreateCustomFieldDefinition.to_json())

# convert the object into a dict
create_custom_field_definition_dict = create_custom_field_definition_instance.to_dict()
# create an instance of CreateCustomFieldDefinition from a dict
create_custom_field_definition_from_dict = CreateCustomFieldDefinition.from_dict(create_custom_field_definition_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


