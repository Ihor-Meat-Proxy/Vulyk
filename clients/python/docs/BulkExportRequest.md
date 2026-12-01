# BulkExportRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_ids** | **List[UUID]** |  | 
**locale** | **str** |  | [optional] 
**results** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.bulk_export_request import BulkExportRequest

# TODO update the JSON string below
json = "{}"
# create an instance of BulkExportRequest from a JSON string
bulk_export_request_instance = BulkExportRequest.from_json(json)
# print the JSON string representation of the object
print(BulkExportRequest.to_json())

# convert the object into a dict
bulk_export_request_dict = bulk_export_request_instance.to_dict()
# create an instance of BulkExportRequest from a dict
bulk_export_request_from_dict = BulkExportRequest.from_dict(bulk_export_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


