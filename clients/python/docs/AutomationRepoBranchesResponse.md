# AutomationRepoBranchesResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**branches** | [**List[AutomationRepoBranch]**](AutomationRepoBranch.md) |  | 

## Example

```python
from vulyk_client.models.automation_repo_branches_response import AutomationRepoBranchesResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AutomationRepoBranchesResponse from a JSON string
automation_repo_branches_response_instance = AutomationRepoBranchesResponse.from_json(json)
# print the JSON string representation of the object
print(AutomationRepoBranchesResponse.to_json())

# convert the object into a dict
automation_repo_branches_response_dict = automation_repo_branches_response_instance.to_dict()
# create an instance of AutomationRepoBranchesResponse from a dict
automation_repo_branches_response_from_dict = AutomationRepoBranchesResponse.from_dict(automation_repo_branches_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


