# GenerateCodeResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**code** | **str** |  | 
**context_files** | [**List[ContextFileRef]**](ContextFileRef.md) | Repo files included in the LLM prompt (empty when no automation repo). | [optional] 
**framework** | **str** |  | 
**model** | **str** |  | 
**provider** | **str** |  | 

## Example

```python
from vulyk_client.models.generate_code_response import GenerateCodeResponse

# TODO update the JSON string below
json = "{}"
# create an instance of GenerateCodeResponse from a JSON string
generate_code_response_instance = GenerateCodeResponse.from_json(json)
# print the JSON string representation of the object
print(GenerateCodeResponse.to_json())

# convert the object into a dict
generate_code_response_dict = generate_code_response_instance.to_dict()
# create an instance of GenerateCodeResponse from a dict
generate_code_response_from_dict = GenerateCodeResponse.from_dict(generate_code_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


