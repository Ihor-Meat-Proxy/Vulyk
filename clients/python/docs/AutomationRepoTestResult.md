# AutomationRepoTestResult


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**commit_sha** | **str** |  | [optional] 
**error_code** | **str** |  | [optional] 
**message** | **str** |  | 
**ok** | **bool** |  | 
**rate_limit_reset_at** | **datetime** |  | [optional] 

## Example

```python
from vulyk_client.models.automation_repo_test_result import AutomationRepoTestResult

# TODO update the JSON string below
json = "{}"
# create an instance of AutomationRepoTestResult from a JSON string
automation_repo_test_result_instance = AutomationRepoTestResult.from_json(json)
# print the JSON string representation of the object
print(AutomationRepoTestResult.to_json())

# convert the object into a dict
automation_repo_test_result_dict = automation_repo_test_result_instance.to_dict()
# create an instance of AutomationRepoTestResult from a dict
automation_repo_test_result_from_dict = AutomationRepoTestResult.from_dict(automation_repo_test_result_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


