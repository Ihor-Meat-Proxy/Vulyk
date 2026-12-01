# CustomFieldDefinitionDetail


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
**in_use** | **bool** | True when stored values exist; hard-delete should be blocked. | [optional] 
**project_ids** | **List[UUID]** |  | [optional] 
**project_overrides** | [**List[CustomFieldProjectOverride]**](CustomFieldProjectOverride.md) |  | [optional] 

## Example

```python
from vulyk_client.models.custom_field_definition_detail import CustomFieldDefinitionDetail

# TODO update the JSON string below
json = "{}"
# create an instance of CustomFieldDefinitionDetail from a JSON string
custom_field_definition_detail_instance = CustomFieldDefinitionDetail.from_json(json)
# print the JSON string representation of the object
print(CustomFieldDefinitionDetail.to_json())

# convert the object into a dict
custom_field_definition_detail_dict = custom_field_definition_detail_instance.to_dict()
# create an instance of CustomFieldDefinitionDetail from a dict
custom_field_definition_detail_from_dict = CustomFieldDefinitionDetail.from_dict(custom_field_definition_detail_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


