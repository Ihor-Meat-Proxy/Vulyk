# TestAutomationRepoBody

Probe connectivity from unsaved form values (no repo id required).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**branch** | **str** |  | [optional] 
**project_ids** | **List[UUID]** | Optional projects used for RBAC when auth is required. | [optional] 
**provider** | **str** |  | 
**remote_url** | **str** |  | 
**subpath** | **str** |  | [optional] 
**token** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.test_automation_repo_body import TestAutomationRepoBody

# TODO update the JSON string below
json = "{}"
# create an instance of TestAutomationRepoBody from a JSON string
test_automation_repo_body_instance = TestAutomationRepoBody.from_json(json)
# print the JSON string representation of the object
print(TestAutomationRepoBody.to_json())

# convert the object into a dict
test_automation_repo_body_dict = test_automation_repo_body_instance.to_dict()
# create an instance of TestAutomationRepoBody from a dict
test_automation_repo_body_from_dict = TestAutomationRepoBody.from_dict(test_automation_repo_body_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


