# RunCaseResultsPage


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[RunCaseResultRow]**](RunCaseResultRow.md) |  | 
**limit** | **int** |  | 
**offset** | **int** |  | 
**total** | **int** |  | 

## Example

```python
from vulyk_client.models.run_case_results_page import RunCaseResultsPage

# TODO update the JSON string below
json = "{}"
# create an instance of RunCaseResultsPage from a JSON string
run_case_results_page_instance = RunCaseResultsPage.from_json(json)
# print the JSON string representation of the object
print(RunCaseResultsPage.to_json())

# convert the object into a dict
run_case_results_page_dict = run_case_results_page_instance.to_dict()
# create an instance of RunCaseResultsPage from a dict
run_case_results_page_from_dict = RunCaseResultsPage.from_dict(run_case_results_page_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


