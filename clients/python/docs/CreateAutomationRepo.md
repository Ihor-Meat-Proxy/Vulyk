# CreateAutomationRepo


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**actions_token** | **str** | GitHub Actions write token (workflow_dispatch); encrypted at rest. | [optional] 
**branch** | **str** |  | [optional] 
**ci_workflow_file** | **str** |  | [optional] 
**ci_workflow_ref** | **str** |  | [optional] 
**name** | **str** |  | 
**poll_interval_minutes** | **int** | Poll interval minutes; omit for default 15; &#x60;0&#x60; disables. | [optional] 
**project_ids** | **List[UUID]** | Projects to attach (many-to-many). | [optional] 
**provider** | **str** |  | 
**remote_url** | **str** |  | 
**subpath** | **str** |  | [optional] 
**token** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.create_automation_repo import CreateAutomationRepo

# TODO update the JSON string below
json = "{}"
# create an instance of CreateAutomationRepo from a JSON string
create_automation_repo_instance = CreateAutomationRepo.from_json(json)
# print the JSON string representation of the object
print(CreateAutomationRepo.to_json())

# convert the object into a dict
create_automation_repo_dict = create_automation_repo_instance.to_dict()
# create an instance of CreateAutomationRepo from a dict
create_automation_repo_from_dict = CreateAutomationRepo.from_dict(create_automation_repo_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


