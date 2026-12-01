# RequirementCoverageDetail


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**coverage_percent** | **float** |  | 
**covered** | [**List[CoverageDetailRow]**](CoverageDetailRow.md) |  | 
**covered_requirements** | **int** |  | 
**project_id** | **UUID** |  | 
**total_requirements** | **int** |  | 
**uncovered** | [**List[CoverageDetailRow]**](CoverageDetailRow.md) |  | 
**uncovered_requirements** | **int** |  | 

## Example

```python
from vulyk_client.models.requirement_coverage_detail import RequirementCoverageDetail

# TODO update the JSON string below
json = "{}"
# create an instance of RequirementCoverageDetail from a JSON string
requirement_coverage_detail_instance = RequirementCoverageDetail.from_json(json)
# print the JSON string representation of the object
print(RequirementCoverageDetail.to_json())

# convert the object into a dict
requirement_coverage_detail_dict = requirement_coverage_detail_instance.to_dict()
# create an instance of RequirementCoverageDetail from a dict
requirement_coverage_detail_from_dict = RequirementCoverageDetail.from_dict(requirement_coverage_detail_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


