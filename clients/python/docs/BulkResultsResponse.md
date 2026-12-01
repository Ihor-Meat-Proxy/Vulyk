# BulkResultsResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**auto_created_cases** | [**List[AutoCreatedCaseSummary]**](AutoCreatedCaseSummary.md) | Draft cases created (or previewed) for unmatched results under the project policy. | [optional] 
**dry_run** | **bool** | Echo of the request dry-run flag. | [optional] 
**idempotent_replays** | **int** | Duplicate &#x60;(external_id, status)&#x60; retries within the same run that were skipped. | [optional] 
**inserted** | **int** |  | 
**job_id** | **UUID** |  | [optional] 
**unmatched_case_keys** | **List[str]** |  | 
**updated** | **int** |  | 

## Example

```python
from vulyk_client.models.bulk_results_response import BulkResultsResponse

# TODO update the JSON string below
json = "{}"
# create an instance of BulkResultsResponse from a JSON string
bulk_results_response_instance = BulkResultsResponse.from_json(json)
# print the JSON string representation of the object
print(BulkResultsResponse.to_json())

# convert the object into a dict
bulk_results_response_dict = bulk_results_response_instance.to_dict()
# create an instance of BulkResultsResponse from a dict
bulk_results_response_from_dict = BulkResultsResponse.from_dict(bulk_results_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


