# IterationDashboard


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**campaign_name** | **str** |  | 
**campaign_path** | **List[str]** |  | 
**flaky_tests** | [**List[FlakyTestSummary]**](FlakyTestSummary.md) |  | 
**iteration** | [**Iteration**](Iteration.md) |  | 
**pass_rate_trend** | [**List[PassRatePoint]**](PassRatePoint.md) |  | 
**slowest_tests** | [**List[SlowTestSummary]**](SlowTestSummary.md) |  | 
**status_counts** | [**IterationStatusCounts**](IterationStatusCounts.md) |  | 

## Example

```python
from vulyk_client.models.iteration_dashboard import IterationDashboard

# TODO update the JSON string below
json = "{}"
# create an instance of IterationDashboard from a JSON string
iteration_dashboard_instance = IterationDashboard.from_json(json)
# print the JSON string representation of the object
print(IterationDashboard.to_json())

# convert the object into a dict
iteration_dashboard_dict = iteration_dashboard_instance.to_dict()
# create an instance of IterationDashboard from a dict
iteration_dashboard_from_dict = IterationDashboard.from_dict(iteration_dashboard_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


