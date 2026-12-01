# GenerateCasesResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**drafts** | [**List[GeneratedCaseDraft]**](GeneratedCaseDraft.md) |  | 
**model** | **str** |  | 
**persisted** | [**List[TestCaseDetail]**](TestCaseDetail.md) |  | 
**provider** | **str** |  | 

## Example

```python
from vulyk_client.models.generate_cases_response import GenerateCasesResponse

# TODO update the JSON string below
json = "{}"
# create an instance of GenerateCasesResponse from a JSON string
generate_cases_response_instance = GenerateCasesResponse.from_json(json)
# print the JSON string representation of the object
print(GenerateCasesResponse.to_json())

# convert the object into a dict
generate_cases_response_dict = generate_cases_response_instance.to_dict()
# create an instance of GenerateCasesResponse from a dict
generate_cases_response_from_dict = GenerateCasesResponse.from_dict(generate_cases_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


