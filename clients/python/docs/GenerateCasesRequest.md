# GenerateCasesRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_ids** | **List[UUID]** | Existing cases to include as context (#245). | [optional] 
**config_id** | **UUID** |  | [optional] 
**count** | **int** |  | [optional] 
**document_ids** | **List[UUID]** | Uploaded project document ids (#245). | [optional] 
**exclude_paths** | **List[str]** |  | [optional] 
**file_paths** | **List[str]** |  | [optional] 
**include_paths** | **List[str]** |  | [optional] 
**persist** | **bool** | When true, persist generated drafts as cases (still reviewable). | [optional] 
**repo_id** | **UUID** | Linked automation repo for indexed file context (#245). | [optional] 
**repo_query** | **str** |  | [optional] 
**requirement_ids** | **List[UUID]** |  | [optional] 
**requirements_text** | **str** | Free-text requirements (used when requirement_ids is empty). | [optional] 
**suite_id** | **UUID** |  | [optional] 
**token_budget** | **int** | Soft token budget when assembling context (default 8000). | [optional] 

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


