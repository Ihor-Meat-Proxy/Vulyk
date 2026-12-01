# LlmContextPreset


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **datetime** |  | 
**created_by** | **UUID** |  | [optional] 
**id** | **UUID** |  | 
**name** | **str** |  | 
**payload** | **object** |  | 
**project_id** | **UUID** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.llm_context_preset import LlmContextPreset

# TODO update the JSON string below
json = "{}"
# create an instance of LlmContextPreset from a JSON string
llm_context_preset_instance = LlmContextPreset.from_json(json)
# print the JSON string representation of the object
print(LlmContextPreset.to_json())

# convert the object into a dict
llm_context_preset_dict = llm_context_preset_instance.to_dict()
# create an instance of LlmContextPreset from a dict
llm_context_preset_from_dict = LlmContextPreset.from_dict(llm_context_preset_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


