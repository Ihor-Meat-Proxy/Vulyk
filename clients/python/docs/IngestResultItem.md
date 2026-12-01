# IngestResultItem

Legacy/simple bulk item used by MCP-friendly `POST .../results`.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**automation_id** | **str** |  | [optional] 
**case_id** | **UUID** |  | [optional] 
**case_key** | **str** |  | [optional] 
**duration_ms** | **int** |  | [optional] 
**external_id** | **str** |  | [optional] 
**message** | **str** |  | [optional] 
**raw** | **object** |  | [optional] 
**source** | **str** |  | [optional] 
**status** | **str** |  | 

## Example

```python
from vulyk_client.models.ingest_result_item import IngestResultItem

# TODO update the JSON string below
json = "{}"
# create an instance of IngestResultItem from a JSON string
ingest_result_item_instance = IngestResultItem.from_json(json)
# print the JSON string representation of the object
print(IngestResultItem.to_json())

# convert the object into a dict
ingest_result_item_dict = ingest_result_item_instance.to_dict()
# create an instance of IngestResultItem from a dict
ingest_result_item_from_dict = IngestResultItem.from_dict(ingest_result_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


