# UpdateCustomField


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | [optional] 
**default_value** | **object** |  | [optional] 
**field_type** | **str** |  | [optional] 
**help_text** | **str** |  | [optional] 
**name** | **str** |  | [optional] 
**option_list_id** | **UUID** |  | [optional] 
**options** | **object** |  | [optional] 
**required** | **bool** |  | [optional] 
**show_in_filters** | **bool** |  | [optional] 
**show_in_list** | **bool** |  | [optional] 
**sort_order** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.update_custom_field import UpdateCustomField

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateCustomField from a JSON string
update_custom_field_instance = UpdateCustomField.from_json(json)
# print the JSON string representation of the object
print(UpdateCustomField.to_json())

# convert the object into a dict
update_custom_field_dict = update_custom_field_instance.to_dict()
# create an instance of UpdateCustomField from a dict
update_custom_field_from_dict = UpdateCustomField.from_dict(update_custom_field_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


