# BulkResultsRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**dry_run** | **bool** | When true, report cases that would be auto-created without persisting creates. | [optional] 
**results** | [**List[BulkResultItem]**](BulkResultItem.md) |  | 
**upsert** | **bool** | Deprecated: results are append-only. When true with a matching external_id, a new history row is still inserted (never overwritten). Kept for API compat. | [optional] 

## Example

```python
from vulyk_client.models.bulk_results_request import BulkResultsRequest

# TODO update the JSON string below
json = "{}"
# create an instance of BulkResultsRequest from a JSON string
bulk_results_request_instance = BulkResultsRequest.from_json(json)
# print the JSON string representation of the object
print(BulkResultsRequest.to_json())

# convert the object into a dict
bulk_results_request_dict = bulk_results_request_instance.to_dict()
# create an instance of BulkResultsRequest from a dict
bulk_results_request_from_dict = BulkResultsRequest.from_dict(bulk_results_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


