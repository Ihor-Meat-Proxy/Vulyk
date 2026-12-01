# CreateLlmContextPreset


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **str** |  | 
**payload** | **object** | Stored selection (same shape as context-preview / generate-cases context fields). | 

## Example

```python
from vulyk_client.models.create_llm_context_preset import CreateLlmContextPreset

# TODO update the JSON string below
json = "{}"
# create an instance of CreateLlmContextPreset from a JSON string
create_llm_context_preset_instance = CreateLlmContextPreset.from_json(json)
# print the JSON string representation of the object
print(CreateLlmContextPreset.to_json())

# convert the object into a dict
create_llm_context_preset_dict = create_llm_context_preset_instance.to_dict()
# create an instance of CreateLlmContextPreset from a dict
create_llm_context_preset_from_dict = CreateLlmContextPreset.from_dict(create_llm_context_preset_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


