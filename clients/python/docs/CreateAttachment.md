# CreateAttachment


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**content_base64** | **str** | Base64-encoded file body (kept small for Phase 1; object storage later). | 
**content_type** | **str** |  | [optional] 
**entity_id** | **UUID** |  | 
**entity_type** | **str** |  | 
**filename** | **str** |  | 

## Example

```python
from vulyk_client.models.create_attachment import CreateAttachment

# TODO update the JSON string below
json = "{}"
# create an instance of CreateAttachment from a JSON string
create_attachment_instance = CreateAttachment.from_json(json)
# print the JSON string representation of the object
print(CreateAttachment.to_json())

# convert the object into a dict
create_attachment_dict = create_attachment_instance.to_dict()
# create an instance of CreateAttachment from a dict
create_attachment_from_dict = CreateAttachment.from_dict(create_attachment_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


