# SetCustomFieldValue


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**field_id** | **UUID** |  | 
**value** | **object** |  | 

## Example

```python
from vulyk_client.models.set_custom_field_value import SetCustomFieldValue

# TODO update the JSON string below
json = "{}"
# create an instance of SetCustomFieldValue from a JSON string
set_custom_field_value_instance = SetCustomFieldValue.from_json(json)
# print the JSON string representation of the object
print(SetCustomFieldValue.to_json())

# convert the object into a dict
set_custom_field_value_dict = set_custom_field_value_instance.to_dict()
# create an instance of SetCustomFieldValue from a dict
set_custom_field_value_from_dict = SetCustomFieldValue.from_dict(set_custom_field_value_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


