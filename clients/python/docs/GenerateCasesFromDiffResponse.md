# GenerateCasesFromDiffResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**base_ref** | **str** |  | 
**drafts** | [**List[GeneratedCaseDraft]**](GeneratedCaseDraft.md) |  | 
**generation** | [**CaseGenerationSource**](CaseGenerationSource.md) |  | [optional] 
**head_ref** | **str** |  | 
**head_sha** | **str** |  | [optional] 
**model** | **str** |  | 
**persisted** | [**List[TestCaseDetail]**](TestCaseDetail.md) |  | 
**provider** | **str** |  | 
**pull_number** | **int** |  | [optional] 
**pull_url** | **str** |  | [optional] 
**selected_approx_tokens** | **int** |  | 
**selected_files** | [**List[DiffFileEntry]**](DiffFileEntry.md) |  | 

## Example

```python
from vulyk_client.models.generate_cases_from_diff_response import GenerateCasesFromDiffResponse

# TODO update the JSON string below
json = "{}"
# create an instance of GenerateCasesFromDiffResponse from a JSON string
generate_cases_from_diff_response_instance = GenerateCasesFromDiffResponse.from_json(json)
# print the JSON string representation of the object
print(GenerateCasesFromDiffResponse.to_json())

# convert the object into a dict
generate_cases_from_diff_response_dict = generate_cases_from_diff_response_instance.to_dict()
# create an instance of GenerateCasesFromDiffResponse from a dict
generate_cases_from_diff_response_from_dict = GenerateCasesFromDiffResponse.from_dict(generate_cases_from_diff_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


