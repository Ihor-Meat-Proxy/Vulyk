# UpdateLlmConfig


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**api_key** | **str** | Set to empty string to clear the stored key. | [optional] 
**base_url** | **str** |  | [optional] 
**extra** | **object** |  | [optional] 
**is_default** | **bool** |  | [optional] 
**model** | **str** |  | [optional] 
**name** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_llm_config import UpdateLlmConfig

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateLlmConfig from a JSON string
update_llm_config_instance = UpdateLlmConfig.from_json(json)
# print the JSON string representation of the object
print(UpdateLlmConfig.to_json())

# convert the object into a dict
update_llm_config_dict = update_llm_config_instance.to_dict()
# create an instance of UpdateLlmConfig from a dict
update_llm_config_from_dict = UpdateLlmConfig.from_dict(update_llm_config_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


