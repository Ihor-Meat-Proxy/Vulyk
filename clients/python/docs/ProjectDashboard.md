# ProjectDashboard


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**coverage** | [**RequirementCoverageReport**](RequirementCoverageReport.md) |  | 
**flaky** | [**FlakyReport**](FlakyReport.md) |  | 
**project_id** | **UUID** |  | 
**project_key** | **str** |  | 
**project_name** | **str** |  | 
**recent_run_summaries** | [**List[RunSummaryReport]**](RunSummaryReport.md) |  | 
**total_cases** | **int** |  | 
**total_requirements** | **int** |  | 
**total_runs** | **int** |  | 
**trends** | [**PassFailTrends**](PassFailTrends.md) |  | 

## Example

```python
from vulyk_client.models.project_dashboard import ProjectDashboard

# TODO update the JSON string below
json = "{}"
# create an instance of ProjectDashboard from a JSON string
project_dashboard_instance = ProjectDashboard.from_json(json)
# print the JSON string representation of the object
print(ProjectDashboard.to_json())

# convert the object into a dict
project_dashboard_dict = project_dashboard_instance.to_dict()
# create an instance of ProjectDashboard from a dict
project_dashboard_from_dict = ProjectDashboard.from_dict(project_dashboard_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


