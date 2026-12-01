# BulkIngestResults


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**results** | [**List[IngestResultItem]**](IngestResultItem.md) |  | 

## Example

```python
from vulyk_client.models.bulk_ingest_results import BulkIngestResults

# TODO update the JSON string below
json = "{}"
# create an instance of BulkIngestResults from a JSON string
bulk_ingest_results_instance = BulkIngestResults.from_json(json)
# print the JSON string representation of the object
print(BulkIngestResults.to_json())

# convert the object into a dict
bulk_ingest_results_dict = bulk_ingest_results_instance.to_dict()
# create an instance of BulkIngestResults from a dict
bulk_ingest_results_from_dict = BulkIngestResults.from_dict(bulk_ingest_results_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


