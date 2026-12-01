# UpdateAutomationRepo


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**actions_token** | **str** | Omit to leave unchanged; empty string clears. | [optional] 
**branch** | **str** |  | [optional] 
**ci_workflow_file** | **str** |  | [optional] 
**ci_workflow_ref** | **str** |  | [optional] 
**name** | **str** |  | [optional] 
**poll_interval_minutes** | **int** |  | [optional] 
**project_ids** | **List[UUID]** |  | [optional] 
**provider** | **str** |  | [optional] 
**remote_url** | **str** |  | [optional] 
**rotate_webhook_secret** | **bool** | When true, rotate the webhook secret. | [optional] 
**subpath** | **str** |  | [optional] 
**token** | **str** | Omit to leave unchanged; empty string clears. | [optional] 

## Example

```python
from vulyk_client.models.update_automation_repo import UpdateAutomationRepo

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateAutomationRepo from a JSON string
update_automation_repo_instance = UpdateAutomationRepo.from_json(json)
# print the JSON string representation of the object
print(UpdateAutomationRepo.to_json())

# convert the object into a dict
update_automation_repo_dict = update_automation_repo_instance.to_dict()
# create an instance of UpdateAutomationRepo from a dict
update_automation_repo_from_dict = UpdateAutomationRepo.from_dict(update_automation_repo_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


