# Requirement


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**acceptance_criteria** | **str** |  | [optional] 
**created_at** | **datetime** |  | 
**custom_fields** | [**List[CustomFieldValue]**](CustomFieldValue.md) | Populated on get; empty on list responses. | [optional] 
**description** | **str** |  | 
**external_id** | **str** |  | [optional] 
**external_key** | **str** |  | [optional] 
**folder_id** | **UUID** |  | [optional] 
**id** | **UUID** |  | 
**metadata** | **object** |  | 
**project_id** | **UUID** |  | 
**source** | **str** |  | 
**title** | **str** |  | 
**updated_at** | **datetime** |  | 
**url** | **str** |  | 

## Example

```python
from vulyk_client.models.requirement import Requirement

# TODO update the JSON string below
json = "{}"
# create an instance of Requirement from a JSON string
requirement_instance = Requirement.from_json(json)
# print the JSON string representation of the object
print(Requirement.to_json())

# convert the object into a dict
requirement_dict = requirement_instance.to_dict()
# create an instance of Requirement from a dict
requirement_from_dict = Requirement.from_dict(requirement_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


