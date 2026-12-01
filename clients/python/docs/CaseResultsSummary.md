# CaseResultsSummary


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**blocked** | **int** |  | 
**case_id** | **UUID** |  | 
**failed** | **int** |  | 
**latest_executed_at** | **datetime** |  | [optional] 
**latest_status** | **str** |  | [optional] 
**pass_rate** | **float** | Pass rate over decided results (Passed / (Passed + Failed)). | 
**passed** | **int** |  | 
**retest** | **int** |  | 
**skipped** | **int** |  | 
**total_results** | **int** |  | 

## Example

```python
from vulyk_client.models.case_results_summary import CaseResultsSummary

# TODO update the JSON string below
json = "{}"
# create an instance of CaseResultsSummary from a JSON string
case_results_summary_instance = CaseResultsSummary.from_json(json)
# print the JSON string representation of the object
print(CaseResultsSummary.to_json())

# convert the object into a dict
case_results_summary_dict = case_results_summary_instance.to_dict()
# create an instance of CaseResultsSummary from a dict
case_results_summary_from_dict = CaseResultsSummary.from_dict(case_results_summary_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


