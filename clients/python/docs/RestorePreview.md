# RestorePreview


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**applied** | **bool** |  | 
**conflicts** | [**List[RestoreConflict]**](RestoreConflict.md) |  | 
**counts** | [**RestoreCounts**](RestoreCounts.md) |  | 
**custom_field_mappings** | [**List[BackupFieldMapping]**](BackupFieldMapping.md) |  | 
**dry_run** | **bool** |  | 
**mode** | **str** |  | 
**project_key** | **str** |  | 
**schema_version** | **str** |  | 
**warnings** | **List[str]** |  | 

## Example

```python
from vulyk_client.models.restore_preview import RestorePreview

# TODO update the JSON string below
json = "{}"
# create an instance of RestorePreview from a JSON string
restore_preview_instance = RestorePreview.from_json(json)
# print the JSON string representation of the object
print(RestorePreview.to_json())

# convert the object into a dict
restore_preview_dict = restore_preview_instance.to_dict()
# create an instance of RestorePreview from a dict
restore_preview_from_dict = RestorePreview.from_dict(restore_preview_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


