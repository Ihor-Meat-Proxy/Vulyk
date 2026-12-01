# DeleteRequirementFolderQuery

Options when deleting a non-empty requirement folder.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**on_nonempty** | **str** | &#x60;move_to_parent&#x60; (default) reparents requirements/children to the deleted folder&#39;s parent. &#x60;delete_requirements&#x60; deletes requirements in this folder (and descendants). | [optional] 

## Example

```python
from vulyk_client.models.delete_requirement_folder_query import DeleteRequirementFolderQuery

# TODO update the JSON string below
json = "{}"
# create an instance of DeleteRequirementFolderQuery from a JSON string
delete_requirement_folder_query_instance = DeleteRequirementFolderQuery.from_json(json)
# print the JSON string representation of the object
print(DeleteRequirementFolderQuery.to_json())

# convert the object into a dict
delete_requirement_folder_query_dict = delete_requirement_folder_query_instance.to_dict()
# create an instance of DeleteRequirementFolderQuery from a dict
delete_requirement_folder_query_from_dict = DeleteRequirementFolderQuery.from_dict(delete_requirement_folder_query_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


