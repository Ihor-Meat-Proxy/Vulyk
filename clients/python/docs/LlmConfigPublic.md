# LlmConfigPublic


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**base_url** | **str** |  | [optional] 
**created_at** | **datetime** |  | 
**extra** | **object** |  | 
**has_api_key** | **bool** |  | 
**id** | **UUID** |  | 
**is_default** | **bool** |  | 
**model** | **str** |  | 
**name** | **str** |  | 
**project_id** | **UUID** |  | [optional] 
**provider** | **str** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.llm_config_public import LlmConfigPublic

# TODO update the JSON string below
json = "{}"
# create an instance of LlmConfigPublic from a JSON string
llm_config_public_instance = LlmConfigPublic.from_json(json)
# print the JSON string representation of the object
print(LlmConfigPublic.to_json())

# convert the object into a dict
llm_config_public_dict = llm_config_public_instance.to_dict()
# create an instance of LlmConfigPublic from a dict
llm_config_public_from_dict = LlmConfigPublic.from_dict(llm_config_public_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


