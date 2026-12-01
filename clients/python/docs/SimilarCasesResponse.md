# SimilarCasesResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | 
**neighbors** | [**List[SimilarCaseNeighbor]**](SimilarCaseNeighbor.md) |  | 

## Example

```python
from vulyk_client.models.similar_cases_response import SimilarCasesResponse

# TODO update the JSON string below
json = "{}"
# create an instance of SimilarCasesResponse from a JSON string
similar_cases_response_instance = SimilarCasesResponse.from_json(json)
# print the JSON string representation of the object
print(SimilarCasesResponse.to_json())

# convert the object into a dict
similar_cases_response_dict = similar_cases_response_instance.to_dict()
# create an instance of SimilarCasesResponse from a dict
similar_cases_response_from_dict = SimilarCasesResponse.from_dict(similar_cases_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


