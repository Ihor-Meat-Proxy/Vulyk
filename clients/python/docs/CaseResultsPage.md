# CaseResultsPage


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[TestResultHistoryItem]**](TestResultHistoryItem.md) |  | 
**limit** | **int** |  | 
**offset** | **int** |  | 
**summary** | [**CaseResultsSummary**](CaseResultsSummary.md) |  | 
**total** | **int** |  | 

## Example

```python
from vulyk_client.models.case_results_page import CaseResultsPage

# TODO update the JSON string below
json = "{}"
# create an instance of CaseResultsPage from a JSON string
case_results_page_instance = CaseResultsPage.from_json(json)
# print the JSON string representation of the object
print(CaseResultsPage.to_json())

# convert the object into a dict
case_results_page_dict = case_results_page_instance.to_dict()
# create an instance of CaseResultsPage from a dict
case_results_page_from_dict = CaseResultsPage.from_dict(case_results_page_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


