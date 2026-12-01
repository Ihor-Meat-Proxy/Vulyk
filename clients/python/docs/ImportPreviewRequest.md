# ImportPreviewRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**content** | **str** | Raw file contents (UTF-8 text or base64 for binary — Phase 1 expects UTF-8). | 
**field_mapping** | [**FieldMapping**](FieldMapping.md) |  | [optional] 
**format** | **str** |  | 
**importer_id** | **str** |  | 
**options** | **object** |  | [optional] 

## Example

```python
from vulyk_client.models.import_preview_request import ImportPreviewRequest

# TODO update the JSON string below
json = "{}"
# create an instance of ImportPreviewRequest from a JSON string
import_preview_request_instance = ImportPreviewRequest.from_json(json)
# print the JSON string representation of the object
print(ImportPreviewRequest.to_json())

# convert the object into a dict
import_preview_request_dict = import_preview_request_instance.to_dict()
# create an instance of ImportPreviewRequest from a dict
import_preview_request_from_dict = ImportPreviewRequest.from_dict(import_preview_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


