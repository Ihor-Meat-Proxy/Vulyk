# AutomationRepoBranch


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**commit_sha** | **str** |  | [optional] 
**is_new** | **bool** |  | 
**name** | **str** |  | 

## Example

```python
from vulyk_client.models.automation_repo_branch import AutomationRepoBranch

# TODO update the JSON string below
json = "{}"
# create an instance of AutomationRepoBranch from a JSON string
automation_repo_branch_instance = AutomationRepoBranch.from_json(json)
# print the JSON string representation of the object
print(AutomationRepoBranch.to_json())

# convert the object into a dict
automation_repo_branch_dict = automation_repo_branch_instance.to_dict()
# create an instance of AutomationRepoBranch from a dict
automation_repo_branch_from_dict = AutomationRepoBranch.from_dict(automation_repo_branch_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


