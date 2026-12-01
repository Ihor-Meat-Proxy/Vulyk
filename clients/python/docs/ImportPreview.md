# ImportPreview


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cases** | [**List[ImportCaseDraft]**](ImportCaseDraft.md) |  | 
**field_mapping** | [**FieldMapping**](FieldMapping.md) |  | 
**format** | **str** |  | 
**importer_id** | **str** |  | 
**total** | **int** |  | 
**warnings** | **List[str]** |  | [optional] 

## Example

```python
from vulyk_client.models.import_preview import ImportPreview

# TODO update the JSON string below
json = "{}"
# create an instance of ImportPreview from a JSON string
import_preview_instance = ImportPreview.from_json(json)
# print the JSON string representation of the object
print(ImportPreview.to_json())

# convert the object into a dict
import_preview_dict = import_preview_instance.to_dict()
# create an instance of ImportPreview from a dict
import_preview_from_dict = ImportPreview.from_dict(import_preview_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


