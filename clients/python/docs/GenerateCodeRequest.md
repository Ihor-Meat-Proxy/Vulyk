# GenerateCodeRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_ids** | **List[UUID]** |  | 
**config_id** | **UUID** |  | [optional] 
**framework** | **str** |  | [optional] 
**repo_id** | **UUID** | When the project has multiple automation repos, select which to index. | [optional] 

## Example

```python
from vulyk_client.models.generate_code_request import GenerateCodeRequest

# TODO update the JSON string below
json = "{}"
# create an instance of GenerateCodeRequest from a JSON string
generate_code_request_instance = GenerateCodeRequest.from_json(json)
# print the JSON string representation of the object
print(GenerateCodeRequest.to_json())

# convert the object into a dict
generate_code_request_dict = generate_code_request_instance.to_dict()
# create an instance of GenerateCodeRequest from a dict
generate_code_request_from_dict = GenerateCodeRequest.from_dict(generate_code_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


