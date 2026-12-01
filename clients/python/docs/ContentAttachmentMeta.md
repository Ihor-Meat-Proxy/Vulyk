# ContentAttachmentMeta


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**content_type** | **str** |  | 
**entity_key** | **str** | Case key when entity_type &#x3D;&#x3D; case | [optional] 
**entity_type** | **str** |  | 
**filename** | **str** |  | 
**id** | **str** |  | 
**size_bytes** | **int** |  | 

## Example

```python
from vulyk_client.models.content_attachment_meta import ContentAttachmentMeta

# TODO update the JSON string below
json = "{}"
# create an instance of ContentAttachmentMeta from a JSON string
content_attachment_meta_instance = ContentAttachmentMeta.from_json(json)
# print the JSON string representation of the object
print(ContentAttachmentMeta.to_json())

# convert the object into a dict
content_attachment_meta_dict = content_attachment_meta_instance.to_dict()
# create an instance of ContentAttachmentMeta from a dict
content_attachment_meta_from_dict = ContentAttachmentMeta.from_dict(content_attachment_meta_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


