# CreateLlmConfig


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**api_key** | **str** |  | [optional] 
**base_url** | **str** |  | [optional] 
**extra** | **object** |  | [optional] 
**var_global** | **bool** | When true, store as a global config (&#x60;project_id IS NULL&#x60;) available to all projects. | [optional] 
**is_default** | **bool** |  | [optional] 
**model** | **str** |  | [optional] 
**name** | **str** |  | 
**provider** | **str** |  | 

## Example

```python
from vulyk_client.models.create_llm_config import CreateLlmConfig

# TODO update the JSON string below
json = "{}"
# create an instance of CreateLlmConfig from a JSON string
create_llm_config_instance = CreateLlmConfig.from_json(json)
# print the JSON string representation of the object
print(CreateLlmConfig.to_json())

# convert the object into a dict
create_llm_config_dict = create_llm_config_instance.to_dict()
# create an instance of CreateLlmConfig from a dict
create_llm_config_from_dict = CreateLlmConfig.from_dict(create_llm_config_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


