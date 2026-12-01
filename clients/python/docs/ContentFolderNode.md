# ContentFolderNode


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**children** | **List[object]** | Nested folders (Object in OpenAPI to avoid recursion blow-up). | [optional] 
**name** | **str** |  | 
**sort_order** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.content_folder_node import ContentFolderNode

# TODO update the JSON string below
json = "{}"
# create an instance of ContentFolderNode from a JSON string
content_folder_node_instance = ContentFolderNode.from_json(json)
# print the JSON string representation of the object
print(ContentFolderNode.to_json())

# convert the object into a dict
content_folder_node_dict = content_folder_node_instance.to_dict()
# create an instance of ContentFolderNode from a dict
content_folder_node_from_dict = ContentFolderNode.from_dict(content_folder_node_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


