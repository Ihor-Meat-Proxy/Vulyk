# SetProjectDefaultRepo

Mark one linked automation repo as the default for a project.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**repo_id** | **UUID** |  | 

## Example

```python
from vulyk_client.models.set_project_default_repo import SetProjectDefaultRepo

# TODO update the JSON string below
json = "{}"
# create an instance of SetProjectDefaultRepo from a JSON string
set_project_default_repo_instance = SetProjectDefaultRepo.from_json(json)
# print the JSON string representation of the object
print(SetProjectDefaultRepo.to_json())

# convert the object into a dict
set_project_default_repo_dict = set_project_default_repo_instance.to_dict()
# create an instance of SetProjectDefaultRepo from a dict
set_project_default_repo_from_dict = SetProjectDefaultRepo.from_dict(set_project_default_repo_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


