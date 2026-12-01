# AutomationRepoPublic


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**branch** | **str** |  | 
**chunk_count** | **int** |  | 
**ci_workflow_file** | **str** | Workflow file/id for &#x60;workflow_dispatch&#x60; (empty &#x3D; not configured). | 
**ci_workflow_ref** | **str** |  | 
**commit_sha** | **str** |  | [optional] 
**created_at** | **datetime** |  | 
**file_count** | **int** |  | 
**has_actions_token** | **bool** | Encrypted Actions write token is set (workflow_dispatch). | 
**has_token** | **bool** |  | 
**id** | **UUID** |  | 
**index_status** | **str** |  | 
**is_default** | **bool** | When listing for a project: whether this repo is that project&#39;s default. | [optional] 
**last_index_error** | **str** |  | [optional] 
**last_index_trigger** | **str** | How the last index was triggered: &#x60;manual&#x60; | &#x60;webhook&#x60; | &#x60;poll&#x60;. | [optional] 
**last_indexed_at** | **datetime** |  | [optional] 
**name** | **str** |  | 
**poll_interval_minutes** | **int** | Poll interval in minutes; &#x60;0&#x60; disables polling. | 
**project_id** | **UUID** | Legacy singular project link (first/default); prefer &#x60;project_ids&#x60;. | [optional] 
**project_ids** | **List[UUID]** |  | 
**provider** | **str** |  | 
**remote_url** | **str** |  | 
**subpath** | **str** |  | 
**updated_at** | **datetime** |  | 
**webhook_secret** | **str** | Per-repo webhook shared secret (GitHub HMAC / GitLab token). | 
**webhook_url** | **str** | Absolute webhook URL when &#x60;VULYK_BASE_URL&#x60; is set; otherwise a path. | 

## Example

```python
from vulyk_client.models.automation_repo_public import AutomationRepoPublic

# TODO update the JSON string below
json = "{}"
# create an instance of AutomationRepoPublic from a JSON string
automation_repo_public_instance = AutomationRepoPublic.from_json(json)
# print the JSON string representation of the object
print(AutomationRepoPublic.to_json())

# convert the object into a dict
automation_repo_public_dict = automation_repo_public_instance.to_dict()
# create an instance of AutomationRepoPublic from a dict
automation_repo_public_from_dict = AutomationRepoPublic.from_dict(automation_repo_public_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


