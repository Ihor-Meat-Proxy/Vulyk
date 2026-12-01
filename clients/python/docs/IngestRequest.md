# IngestRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**artifacts** | **object** |  | [optional] 
**async_mode** | **bool** | When true (or payload is large), enqueue a background job. | [optional] 
**content** | **str** | Raw payload (XML or JSON text). Prefer multipart/file via CLI for large bodies. | 
**created_by_name** | **str** | Optional CI actor / bot display name (stored on the run when provided). | [optional] 
**dry_run** | **bool** | When true, report cases that would be auto-created without persisting creates. | [optional] 
**environment** | **object** |  | [optional] 
**format** | **str** | &#x60;junit&#x60;, &#x60;vulyk_json&#x60;, &#x60;playwright_json&#x60;, or &#x60;pytest_json&#x60; | 
**source** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.ingest_request import IngestRequest

# TODO update the JSON string below
json = "{}"
# create an instance of IngestRequest from a JSON string
ingest_request_instance = IngestRequest.from_json(json)
# print the JSON string representation of the object
print(IngestRequest.to_json())

# convert the object into a dict
ingest_request_dict = ingest_request_instance.to_dict()
# create an instance of IngestRequest from a dict
ingest_request_from_dict = IngestRequest.from_dict(ingest_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


