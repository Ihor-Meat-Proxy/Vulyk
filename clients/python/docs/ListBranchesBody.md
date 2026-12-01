# ListBranchesBody

List branches from unsaved form values.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**project_ids** | **List[UUID]** |  | [optional] 
**provider** | **str** |  | 
**remote_url** | **str** |  | 
**token** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.list_branches_body import ListBranchesBody

# TODO update the JSON string below
json = "{}"
# create an instance of ListBranchesBody from a JSON string
list_branches_body_instance = ListBranchesBody.from_json(json)
# print the JSON string representation of the object
print(ListBranchesBody.to_json())

# convert the object into a dict
list_branches_body_dict = list_branches_body_instance.to_dict()
# create an instance of ListBranchesBody from a dict
list_branches_body_from_dict = ListBranchesBody.from_dict(list_branches_body_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


