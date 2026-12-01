# UpsertProjectFieldOverride


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**default_value_override** | **object** |  | [optional] 
**enabled** | **bool** |  | [optional] 
**required_override** | **bool** |  | [optional] 

## Example

```python
from vulyk_client.models.upsert_project_field_override import UpsertProjectFieldOverride

# TODO update the JSON string below
json = "{}"
# create an instance of UpsertProjectFieldOverride from a JSON string
upsert_project_field_override_instance = UpsertProjectFieldOverride.from_json(json)
# print the JSON string representation of the object
print(UpsertProjectFieldOverride.to_json())

# convert the object into a dict
upsert_project_field_override_dict = upsert_project_field_override_instance.to_dict()
# create an instance of UpsertProjectFieldOverride from a dict
upsert_project_field_override_from_dict = UpsertProjectFieldOverride.from_dict(upsert_project_field_override_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


