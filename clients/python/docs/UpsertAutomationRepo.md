# UpsertAutomationRepo

Legacy singular upsert body (project-scoped shim).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**actions_token** | **str** |  | [optional] 
**branch** | **str** |  | [optional] 
**ci_workflow_file** | **str** |  | [optional] 
**ci_workflow_ref** | **str** |  | [optional] 
**name** | **str** |  | [optional] 
**poll_interval_minutes** | **int** |  | [optional] 
**provider** | **str** |  | 
**remote_url** | **str** |  | 
**subpath** | **str** |  | [optional] 
**token** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.upsert_automation_repo import UpsertAutomationRepo

# TODO update the JSON string below
json = "{}"
# create an instance of UpsertAutomationRepo from a JSON string
upsert_automation_repo_instance = UpsertAutomationRepo.from_json(json)
# print the JSON string representation of the object
print(UpsertAutomationRepo.to_json())

# convert the object into a dict
upsert_automation_repo_dict = upsert_automation_repo_instance.to_dict()
# create an instance of UpsertAutomationRepo from a dict
upsert_automation_repo_from_dict = UpsertAutomationRepo.from_dict(upsert_automation_repo_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


