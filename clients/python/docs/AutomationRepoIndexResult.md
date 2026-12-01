# AutomationRepoIndexResult


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**chunk_count** | **int** |  | 
**commit_sha** | **str** |  | [optional] 
**error** | **str** |  | [optional] 
**error_code** | **str** |  | [optional] 
**file_count** | **int** |  | 
**last_index_trigger** | **str** |  | [optional] 
**rate_limit_reset_at** | **datetime** |  | [optional] 
**status** | **str** |  | 

## Example

```python
from vulyk_client.models.automation_repo_index_result import AutomationRepoIndexResult

# TODO update the JSON string below
json = "{}"
# create an instance of AutomationRepoIndexResult from a JSON string
automation_repo_index_result_instance = AutomationRepoIndexResult.from_json(json)
# print the JSON string representation of the object
print(AutomationRepoIndexResult.to_json())

# convert the object into a dict
automation_repo_index_result_dict = automation_repo_index_result_instance.to_dict()
# create an instance of AutomationRepoIndexResult from a dict
automation_repo_index_result_from_dict = AutomationRepoIndexResult.from_dict(automation_repo_index_result_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


