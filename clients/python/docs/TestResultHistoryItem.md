# TestResultHistoryItem

A result row enriched for history timelines (run name, executor, counts).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**attachment_count** | **int** |  | 
**defect_count** | **int** |  | 
**executed_by_email** | **str** |  | [optional] 
**executed_by_name** | **str** |  | [optional] 
**result** | [**TestResult**](TestResult.md) |  | 
**run_name** | **str** |  | [optional] 
**steps** | [**List[ResultStep]**](ResultStep.md) |  | 

## Example

```python
from vulyk_client.models.test_result_history_item import TestResultHistoryItem

# TODO update the JSON string below
json = "{}"
# create an instance of TestResultHistoryItem from a JSON string
test_result_history_item_instance = TestResultHistoryItem.from_json(json)
# print the JSON string representation of the object
print(TestResultHistoryItem.to_json())

# convert the object into a dict
test_result_history_item_dict = test_result_history_item_instance.to_dict()
# create an instance of TestResultHistoryItem from a dict
test_result_history_item_from_dict = TestResultHistoryItem.from_dict(test_result_history_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


