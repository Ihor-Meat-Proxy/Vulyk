# SetRepoProjects


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**default_project_id** | **UUID** |  | [optional] 
**project_ids** | **List[UUID]** |  | 

## Example

```python
from vulyk_client.models.set_repo_projects import SetRepoProjects

# TODO update the JSON string below
json = "{}"
# create an instance of SetRepoProjects from a JSON string
set_repo_projects_instance = SetRepoProjects.from_json(json)
# print the JSON string representation of the object
print(SetRepoProjects.to_json())

# convert the object into a dict
set_repo_projects_dict = set_repo_projects_instance.to_dict()
# create an instance of SetRepoProjects from a dict
set_repo_projects_from_dict = SetRepoProjects.from_dict(set_repo_projects_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


