# GenerateCasesRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config_id** | **UUID** |  | [optional] 
**count** | **int** |  | [optional] 
**persist** | **bool** | When true, persist generated drafts as cases (still reviewable). | [optional] 
**requirement_ids** | **List[UUID]** |  | [optional] 
**requirements_text** | **str** | Free-text requirements (used when requirement_ids is empty). | [optional] 
**suite_id** | **UUID** |  | [optional] 

## Example

```python
from vulyk_client.models.generate_cases_request import GenerateCasesRequest

# TODO update the JSON string below
json = "{}"
# create an instance of GenerateCasesRequest from a JSON string
generate_cases_request_instance = GenerateCasesRequest.from_json(json)
# print the JSON string representation of the object
print(GenerateCasesRequest.to_json())

# convert the object into a dict
generate_cases_request_dict = generate_cases_request_instance.to_dict()
# create an instance of GenerateCasesRequest from a dict
generate_cases_request_from_dict = GenerateCasesRequest.from_dict(generate_cases_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


