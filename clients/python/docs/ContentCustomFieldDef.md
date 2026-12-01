# ContentCustomFieldDef


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | [optional] 
**entity** | **str** |  | [optional] 
**field_type** | **str** |  | 
**help_text** | **str** |  | [optional] 
**key** | **str** |  | 
**name** | **str** |  | 
**option_list_key** | **str** |  | [optional] 
**options** | **object** |  | [optional] 
**required** | **bool** |  | [optional] 
**scope** | **str** |  | [optional] 
**sort_order** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.content_custom_field_def import ContentCustomFieldDef

# TODO update the JSON string below
json = "{}"
# create an instance of ContentCustomFieldDef from a JSON string
content_custom_field_def_instance = ContentCustomFieldDef.from_json(json)
# print the JSON string representation of the object
print(ContentCustomFieldDef.to_json())

# convert the object into a dict
content_custom_field_def_dict = content_custom_field_def_instance.to_dict()
# create an instance of ContentCustomFieldDef from a dict
content_custom_field_def_from_dict = ContentCustomFieldDef.from_dict(content_custom_field_def_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


