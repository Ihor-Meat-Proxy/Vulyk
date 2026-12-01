# ContentProjectBundle


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**attachments** | [**List[ContentAttachmentMeta]**](ContentAttachmentMeta.md) |  | [optional] 
**case_folders** | [**List[ContentFolderNode]**](ContentFolderNode.md) |  | [optional] 
**cases** | [**List[ContentCase]**](ContentCase.md) |  | [optional] 
**custom_fields** | [**List[ContentCustomFieldDef]**](ContentCustomFieldDef.md) |  | [optional] 
**option_lists** | [**List[ContentOptionList]**](ContentOptionList.md) |  | [optional] 
**project** | [**ContentArchiveProject**](ContentArchiveProject.md) |  | 
**requirement_folders** | [**List[ContentFolderNode]**](ContentFolderNode.md) |  | [optional] 
**requirements** | [**List[ContentRequirement]**](ContentRequirement.md) |  | [optional] 
**tags** | [**List[ContentTag]**](ContentTag.md) |  | [optional] 
**tombstones** | [**List[ContentTombstone]**](ContentTombstone.md) |  | [optional] 

## Example

```python
from vulyk_client.models.content_project_bundle import ContentProjectBundle

# TODO update the JSON string below
json = "{}"
# create an instance of ContentProjectBundle from a JSON string
content_project_bundle_instance = ContentProjectBundle.from_json(json)
# print the JSON string representation of the object
print(ContentProjectBundle.to_json())

# convert the object into a dict
content_project_bundle_dict = content_project_bundle_instance.to_dict()
# create an instance of ContentProjectBundle from a dict
content_project_bundle_from_dict = ContentProjectBundle.from_dict(content_project_bundle_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


