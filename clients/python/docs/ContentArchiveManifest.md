# ContentArchiveManifest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **str** |  | 
**file_checksums** | [**List[FileChecksum]**](FileChecksum.md) |  | [optional] 
**include_attachments** | **bool** |  | 
**pack_mode** | **str** |  | 
**producer** | **str** |  | 
**project_keys** | **List[str]** |  | [optional] 
**schema_version** | **str** |  | 
**scope** | **str** |  | 

## Example

```python
from vulyk_client.models.content_archive_manifest import ContentArchiveManifest

# TODO update the JSON string below
json = "{}"
# create an instance of ContentArchiveManifest from a JSON string
content_archive_manifest_instance = ContentArchiveManifest.from_json(json)
# print the JSON string representation of the object
print(ContentArchiveManifest.to_json())

# convert the object into a dict
content_archive_manifest_dict = content_archive_manifest_instance.to_dict()
# create an instance of ContentArchiveManifest from a dict
content_archive_manifest_from_dict = ContentArchiveManifest.from_dict(content_archive_manifest_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


