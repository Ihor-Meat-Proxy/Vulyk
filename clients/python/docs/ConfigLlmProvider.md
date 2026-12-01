# ConfigLlmProvider


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config** | **object** |  | 
**enabled** | **bool** |  | 
**model** | **str** |  | [optional] 
**name** | **str** |  | 
**project_key** | **str** |  | [optional] 
**provider** | **str** |  | 

## Example

```python
from vulyk_client.models.config_llm_provider import ConfigLlmProvider

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigLlmProvider from a JSON string
config_llm_provider_instance = ConfigLlmProvider.from_json(json)
# print the JSON string representation of the object
print(ConfigLlmProvider.to_json())

# convert the object into a dict
config_llm_provider_dict = config_llm_provider_instance.to_dict()
# create an instance of ConfigLlmProvider from a dict
config_llm_provider_from_dict = ConfigLlmProvider.from_dict(config_llm_provider_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


