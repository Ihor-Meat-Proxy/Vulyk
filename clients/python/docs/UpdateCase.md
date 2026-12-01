# UpdateCase


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**automation_id** | **str** | Stable automation / CI identifier. &#x60;Some(\&quot;\&quot;)&#x60; clears; omit / null keeps existing. | [optional] 
**change_summary** | **str** |  | [optional] 
**clear_suite** | **bool** | When true, clear suite_id (move case to project root / unfiled). | [optional] 
**description** | **str** |  | [optional] 
**expected_version** | **int** | When set, update fails with 409 unless the case is still at this version (optimistic concurrency / review #7). Omit for last-write-wins clients. | [optional] 
**external_key** | **str** |  | [optional] 
**precondition** | **str** |  | [optional] 
**priority** | **str** |  | [optional] 
**sort_order** | **int** |  | [optional] 
**status** | **str** |  | [optional] 
**steps** | [**List[CreateStep]**](CreateStep.md) |  | [optional] 
**suite_id** | **UUID** |  | [optional] 
**tag_ids** | **List[UUID]** |  | [optional] 
**tag_names** | **List[str]** |  | [optional] 
**title** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_case import UpdateCase

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateCase from a JSON string
update_case_instance = UpdateCase.from_json(json)
# print the JSON string representation of the object
print(UpdateCase.to_json())

# convert the object into a dict
update_case_dict = update_case_instance.to_dict()
# create an instance of UpdateCase from a dict
update_case_from_dict = UpdateCase.from_dict(update_case_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


