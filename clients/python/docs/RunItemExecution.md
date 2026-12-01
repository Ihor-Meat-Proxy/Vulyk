# RunItemExecution


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**history** | [**List[TestResultHistoryItem]**](TestResultHistoryItem.md) | Chronological result history for this run item (append-only timeline). | [optional] 
**item** | [**RunItemView**](RunItemView.md) |  | 
**latest_result** | [**TestResultDetail**](TestResultDetail.md) |  | [optional] 
**steps** | [**List[TestStep]**](TestStep.md) |  | 

## Example

```python
from vulyk_client.models.run_item_execution import RunItemExecution

# TODO update the JSON string below
json = "{}"
# create an instance of RunItemExecution from a JSON string
run_item_execution_instance = RunItemExecution.from_json(json)
# print the JSON string representation of the object
print(RunItemExecution.to_json())

# convert the object into a dict
run_item_execution_dict = run_item_execution_instance.to_dict()
# create an instance of RunItemExecution from a dict
run_item_execution_from_dict = RunItemExecution.from_dict(run_item_execution_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


