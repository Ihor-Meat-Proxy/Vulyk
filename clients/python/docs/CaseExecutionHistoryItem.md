# CaseExecutionHistoryItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**duration_ms** | **int** |  | [optional] 
**exec_number** | **int** |  | 
**executed_by** | **str** |  | [optional] 
**executed_on** | **datetime** |  | 
**iteration_id** | **UUID** |  | [optional] 
**linked_issues** | **int** |  | 
**mode** | **str** |  | 
**path** | **str** |  | 
**plan_type** | **str** | Stable plan kind: &#x60;ci&#x60;, &#x60;iteration&#x60;, or &#x60;run&#x60; (UI localizes the label). | 
**result_id** | **UUID** |  | 
**run_id** | **UUID** |  | 
**status** | **str** |  | 

## Example

```python
from vulyk_client.models.case_execution_history_item import CaseExecutionHistoryItem

# TODO update the JSON string below
json = "{}"
# create an instance of CaseExecutionHistoryItem from a JSON string
case_execution_history_item_instance = CaseExecutionHistoryItem.from_json(json)
# print the JSON string representation of the object
print(CaseExecutionHistoryItem.to_json())

# convert the object into a dict
case_execution_history_item_dict = case_execution_history_item_instance.to_dict()
# create an instance of CaseExecutionHistoryItem from a dict
case_execution_history_item_from_dict = CaseExecutionHistoryItem.from_dict(case_execution_history_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


