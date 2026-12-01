# CustomFieldProjectOverride


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**default_value_override** | **object** |  | [optional] 
**enabled** | **bool** |  | 
**field_id** | **UUID** |  | 
**project_id** | **UUID** |  | 
**required_override** | **bool** |  | [optional] 

## Example

```python
from vulyk_client.models.custom_field_project_override import CustomFieldProjectOverride

# TODO update the JSON string below
json = "{}"
# create an instance of CustomFieldProjectOverride from a JSON string
custom_field_project_override_instance = CustomFieldProjectOverride.from_json(json)
# print the JSON string representation of the object
print(CustomFieldProjectOverride.to_json())

# convert the object into a dict
custom_field_project_override_dict = custom_field_project_override_instance.to_dict()
# create an instance of CustomFieldProjectOverride from a dict
custom_field_project_override_from_dict = CustomFieldProjectOverride.from_dict(custom_field_project_override_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


