# SimilarCaseNeighbor


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case** | [**TestCase**](TestCase.md) |  | 
**duplicate_warning** | **bool** | True when score suggests a likely duplicate (≥ 0.85 or exact title match). | 
**field_diffs** | [**List[CaseFieldDiff]**](CaseFieldDiff.md) |  | 
**score** | **float** | Combined FTS / trigram similarity in &#x60;[0, 1]&#x60; (higher &#x3D; closer). | 

## Example

```python
from vulyk_client.models.similar_case_neighbor import SimilarCaseNeighbor

# TODO update the JSON string below
json = "{}"
# create an instance of SimilarCaseNeighbor from a JSON string
similar_case_neighbor_instance = SimilarCaseNeighbor.from_json(json)
# print the JSON string representation of the object
print(SimilarCaseNeighbor.to_json())

# convert the object into a dict
similar_case_neighbor_dict = similar_case_neighbor_instance.to_dict()
# create an instance of SimilarCaseNeighbor from a dict
similar_case_neighbor_from_dict = SimilarCaseNeighbor.from_dict(similar_case_neighbor_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


