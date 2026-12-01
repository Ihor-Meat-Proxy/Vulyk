# FieldMapping

Field mapping from source columns/keys to Vulyk case fields.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**automation_id** | **str** |  | [optional] 
**custom_fields** | **Dict[str, str]** | Map of Vulyk custom field key → source column/key. | [optional] 
**description** | **str** |  | [optional] 
**key** | **str** |  | [optional] 
**precondition** | **str** |  | [optional] 
**priority** | **str** |  | [optional] 
**status** | **str** |  | [optional] 
**steps** | **str** |  | [optional] 
**suite** | **str** |  | [optional] 
**title** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.field_mapping import FieldMapping

# TODO update the JSON string below
json = "{}"
# create an instance of FieldMapping from a JSON string
field_mapping_instance = FieldMapping.from_json(json)
# print the JSON string representation of the object
print(FieldMapping.to_json())

# convert the object into a dict
field_mapping_dict = field_mapping_instance.to_dict()
# create an instance of FieldMapping from a dict
field_mapping_from_dict = FieldMapping.from_dict(field_mapping_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


