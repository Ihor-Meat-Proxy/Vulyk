# RequirementCoverageRow


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cases_failed** | **int** |  | 
**cases_passed** | **int** |  | 
**cases_with_results** | **int** |  | 
**coverage_percent** | **float** |  | 
**external_key** | **str** |  | [optional] 
**linked_cases** | **int** |  | 
**pass_percent** | **float** |  | 
**requirement_id** | **UUID** |  | 
**source** | **str** |  | 
**title** | **str** |  | 

## Example

```python
from vulyk_client.models.requirement_coverage_row import RequirementCoverageRow

# TODO update the JSON string below
json = "{}"
# create an instance of RequirementCoverageRow from a JSON string
requirement_coverage_row_instance = RequirementCoverageRow.from_json(json)
# print the JSON string representation of the object
print(RequirementCoverageRow.to_json())

# convert the object into a dict
requirement_coverage_row_dict = requirement_coverage_row_instance.to_dict()
# create an instance of RequirementCoverageRow from a dict
requirement_coverage_row_from_dict = RequirementCoverageRow.from_dict(requirement_coverage_row_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


