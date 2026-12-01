# RequirementCoverageReport


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**coverage_percent** | **float** |  | 
**covered_requirements** | **int** |  | 
**project_id** | **UUID** |  | 
**rows** | [**List[RequirementCoverageRow]**](RequirementCoverageRow.md) |  | 
**total_requirements** | **int** |  | 

## Example

```python
from vulyk_client.models.requirement_coverage_report import RequirementCoverageReport

# TODO update the JSON string below
json = "{}"
# create an instance of RequirementCoverageReport from a JSON string
requirement_coverage_report_instance = RequirementCoverageReport.from_json(json)
# print the JSON string representation of the object
print(RequirementCoverageReport.to_json())

# convert the object into a dict
requirement_coverage_report_dict = requirement_coverage_report_instance.to_dict()
# create an instance of RequirementCoverageReport from a dict
requirement_coverage_report_from_dict = RequirementCoverageReport.from_dict(requirement_coverage_report_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


