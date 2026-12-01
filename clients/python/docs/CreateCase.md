# CreateCase


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**automation_id** | **str** | Stable automation / CI identifier (unique per project when set). | [optional] 
**description** | **str** |  | [optional] 
**external_key** | **str** | Original external identifier from an import (stored separately from the Vulyk key). | [optional] 
**key** | **str** | Ignored when present — keys are allocated automatically. Kept optional for API compat. | [optional] 
**precondition** | **str** |  | [optional] 
**priority** | **str** |  | [optional] 
**sort_order** | **int** |  | [optional] 
**status** | **str** |  | [optional] 
**steps** | [**List[CreateStep]**](CreateStep.md) |  | [optional] 
**suite_id** | **UUID** |  | [optional] 
**tag_ids** | **List[UUID]** |  | [optional] 
**tag_names** | **List[str]** |  | [optional] 
**title** | **str** |  | 

## Example

```python
from vulyk_client.models.create_case import CreateCase

# TODO update the JSON string below
json = "{}"
# create an instance of CreateCase from a JSON string
create_case_instance = CreateCase.from_json(json)
# print the JSON string representation of the object
print(CreateCase.to_json())

# convert the object into a dict
create_case_dict = create_case_instance.to_dict()
# create an instance of CreateCase from a dict
create_case_from_dict = CreateCase.from_dict(create_case_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


