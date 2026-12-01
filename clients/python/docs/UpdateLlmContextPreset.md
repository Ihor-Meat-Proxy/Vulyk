# UpdateLlmContextPreset


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **str** |  | [optional] 
**payload** | **object** |  | 

## Example

```python
from vulyk_client.models.update_llm_context_preset import UpdateLlmContextPreset

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateLlmContextPreset from a JSON string
update_llm_context_preset_instance = UpdateLlmContextPreset.from_json(json)
# print the JSON string representation of the object
print(UpdateLlmContextPreset.to_json())

# convert the object into a dict
update_llm_context_preset_dict = update_llm_context_preset_instance.to_dict()
# create an instance of UpdateLlmContextPreset from a dict
update_llm_context_preset_from_dict = UpdateLlmContextPreset.from_dict(update_llm_context_preset_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


