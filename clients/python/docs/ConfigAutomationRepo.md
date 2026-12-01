# ConfigAutomationRepo


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**branch** | **str** |  | [optional] 
**is_default** | **bool** |  | [optional] 
**name** | **str** |  | [optional] 
**project_key** | **str** |  | 
**provider** | **str** |  | 
**remote_url** | **str** |  | 
**subpath** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.config_automation_repo import ConfigAutomationRepo

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigAutomationRepo from a JSON string
config_automation_repo_instance = ConfigAutomationRepo.from_json(json)
# print the JSON string representation of the object
print(ConfigAutomationRepo.to_json())

# convert the object into a dict
config_automation_repo_dict = config_automation_repo_instance.to_dict()
# create an instance of ConfigAutomationRepo from a dict
config_automation_repo_from_dict = ConfigAutomationRepo.from_dict(config_automation_repo_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


