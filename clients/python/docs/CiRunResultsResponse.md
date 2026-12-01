# CiRunResultsResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**auto_created_cases** | [**List[AutoCreatedCaseSummary]**](AutoCreatedCaseSummary.md) |  | [optional] 
**dry_run** | **bool** |  | [optional] 
**idempotent_replays** | **int** |  | 
**inserted** | **int** |  | 
**job_id** | **UUID** |  | [optional] 
**run_id** | **UUID** |  | 
**status** | **str** |  | 
**unmatched_case_keys** | **List[str]** |  | 
**updated** | **int** |  | 

## Example

```python
from vulyk_client.models.ci_run_results_response import CiRunResultsResponse

# TODO update the JSON string below
json = "{}"
# create an instance of CiRunResultsResponse from a JSON string
ci_run_results_response_instance = CiRunResultsResponse.from_json(json)
# print the JSON string representation of the object
print(CiRunResultsResponse.to_json())

# convert the object into a dict
ci_run_results_response_dict = ci_run_results_response_instance.to_dict()
# create an instance of CiRunResultsResponse from a dict
ci_run_results_response_from_dict = CiRunResultsResponse.from_dict(ci_run_results_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


