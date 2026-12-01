# CaseExecutionHistoryPage


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[CaseExecutionHistoryItem]**](CaseExecutionHistoryItem.md) |  | 
**limit** | **int** |  | 
**offset** | **int** |  | 
**pass_rate** | **float** |  | 
**sparkline** | **List[str]** |  | 
**total** | **int** |  | 

## Example

```python
from vulyk_client.models.case_execution_history_page import CaseExecutionHistoryPage

# TODO update the JSON string below
json = "{}"
# create an instance of CaseExecutionHistoryPage from a JSON string
case_execution_history_page_instance = CaseExecutionHistoryPage.from_json(json)
# print the JSON string representation of the object
print(CaseExecutionHistoryPage.to_json())

# convert the object into a dict
case_execution_history_page_dict = case_execution_history_page_instance.to_dict()
# create an instance of CaseExecutionHistoryPage from a dict
case_execution_history_page_from_dict = CaseExecutionHistoryPage.from_dict(case_execution_history_page_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


