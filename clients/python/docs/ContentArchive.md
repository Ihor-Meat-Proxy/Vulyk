# ContentArchive


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**custom_fields** | [**List[ContentCustomFieldDef]**](ContentCustomFieldDef.md) |  | [optional] 
**manifest** | [**ContentArchiveManifest**](ContentArchiveManifest.md) |  | 
**option_lists** | [**List[ContentOptionList]**](ContentOptionList.md) |  | [optional] 
**projects** | [**List[ContentProjectBundle]**](ContentProjectBundle.md) |  | 

## Example

```python
from vulyk_client.models.content_archive import ContentArchive

# TODO update the JSON string below
json = "{}"
# create an instance of ContentArchive from a JSON string
content_archive_instance = ContentArchive.from_json(json)
# print the JSON string representation of the object
print(ContentArchive.to_json())

# convert the object into a dict
content_archive_dict = content_archive_instance.to_dict()
# create an instance of ContentArchive from a dict
content_archive_from_dict = ContentArchive.from_dict(content_archive_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


