# ImportRunRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**content** | **str** |  | 
**dry_run** | **bool** | When true, only return preview without persisting. | [optional] 
**field_mapping** | [**FieldMapping**](FieldMapping.md) |  | [optional] 
**format** | **str** |  | 
**importer_id** | **str** |  | 
**options** | **object** |  | [optional] 

## Example

```python
from vulyk_client.models.import_run_request import ImportRunRequest

# TODO update the JSON string below
json = "{}"
# create an instance of ImportRunRequest from a JSON string
import_run_request_instance = ImportRunRequest.from_json(json)
# print the JSON string representation of the object
print(ImportRunRequest.to_json())

# convert the object into a dict
import_run_request_dict = import_run_request_instance.to_dict()
# create an instance of ImportRunRequest from a dict
import_run_request_from_dict = ImportRunRequest.from_dict(import_run_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


