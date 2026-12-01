# GenerateCasesFromDiffRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**base_ref** | **str** |  | [optional] 
**config_id** | **UUID** |  | [optional] 
**count** | **int** |  | [optional] 
**exclude_paths** | **List[str]** |  | [optional] 
**extra_instructions** | **str** | Extra free-text guidance appended after the diff. | [optional] 
**head_ref** | **str** |  | [optional] 
**include_paths** | **List[str]** |  | [optional] 
**persist** | **bool** |  | [optional] 
**pull_number** | **int** |  | [optional] 
**repo_id** | **UUID** |  | 
**suite_id** | **UUID** |  | [optional] 
**token_budget** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.generate_cases_from_diff_request import GenerateCasesFromDiffRequest

# TODO update the JSON string below
json = "{}"
# create an instance of GenerateCasesFromDiffRequest from a JSON string
generate_cases_from_diff_request_instance = GenerateCasesFromDiffRequest.from_json(json)
# print the JSON string representation of the object
print(GenerateCasesFromDiffRequest.to_json())

# convert the object into a dict
generate_cases_from_diff_request_dict = generate_cases_from_diff_request_instance.to_dict()
# create an instance of GenerateCasesFromDiffRequest from a dict
generate_cases_from_diff_request_from_dict = GenerateCasesFromDiffRequest.from_dict(generate_cases_from_diff_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


