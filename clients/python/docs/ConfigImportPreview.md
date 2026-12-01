# ConfigImportPreview


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**applied** | **bool** |  | 
**conflicts** | [**List[ConfigChangeItem]**](ConfigChangeItem.md) |  | 
**creates** | [**List[ConfigChangeItem]**](ConfigChangeItem.md) |  | 
**dry_run** | **bool** |  | 
**skipped** | [**List[ConfigChangeItem]**](ConfigChangeItem.md) |  | 
**strategy** | **str** |  | 
**updates** | [**List[ConfigChangeItem]**](ConfigChangeItem.md) |  | 

## Example

```python
from vulyk_client.models.config_import_preview import ConfigImportPreview

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigImportPreview from a JSON string
config_import_preview_instance = ConfigImportPreview.from_json(json)
# print the JSON string representation of the object
print(ConfigImportPreview.to_json())

# convert the object into a dict
config_import_preview_dict = config_import_preview_instance.to_dict()
# create an instance of ConfigImportPreview from a dict
config_import_preview_from_dict = ConfigImportPreview.from_dict(config_import_preview_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


