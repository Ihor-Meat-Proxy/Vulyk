# ConfigBundle


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**automation_repos** | [**List[ConfigAutomationRepo]**](ConfigAutomationRepo.md) |  | [optional] 
**custom_fields** | [**List[ConfigCustomField]**](ConfigCustomField.md) |  | [optional] 
**data** | [**ConfigDataSection**](ConfigDataSection.md) |  | [optional] 
**exported_at** | **str** |  | 
**instance** | [**ConfigInstanceSection**](ConfigInstanceSection.md) |  | 
**integrations** | [**List[ConfigIntegration]**](ConfigIntegration.md) |  | [optional] 
**llm_providers** | [**List[ConfigLlmProvider]**](ConfigLlmProvider.md) |  | [optional] 
**option_lists** | [**List[ConfigOptionList]**](ConfigOptionList.md) |  | [optional] 
**projects** | [**List[ConfigProject]**](ConfigProject.md) |  | [optional] 
**roles_memberships** | [**ConfigRolesSection**](ConfigRolesSection.md) |  | [optional] 
**version** | **str** |  | 

## Example

```python
from vulyk_client.models.config_bundle import ConfigBundle

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigBundle from a JSON string
config_bundle_instance = ConfigBundle.from_json(json)
# print the JSON string representation of the object
print(ConfigBundle.to_json())

# convert the object into a dict
config_bundle_dict = config_bundle_instance.to_dict()
# create an instance of ConfigBundle from a dict
config_bundle_from_dict = ConfigBundle.from_dict(config_bundle_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


