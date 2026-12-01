# MilestoneReport

Aggregated counts for a milestone's linked entities and run outcomes.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**campaign_count** | **int** |  | 
**items_blocked** | **int** |  | 
**items_failed** | **int** |  | 
**items_passed** | **int** |  | 
**items_skipped** | **int** |  | 
**items_total** | **int** |  | 
**items_untested** | **int** |  | 
**milestone** | [**Milestone**](Milestone.md) |  | 
**plan_count** | **int** |  | 
**run_count** | **int** |  | 
**runs_failed** | **int** |  | 
**runs_other** | **int** |  | 
**runs_passed** | **int** |  | 

## Example

```python
from vulyk_client.models.milestone_report import MilestoneReport

# TODO update the JSON string below
json = "{}"
# create an instance of MilestoneReport from a JSON string
milestone_report_instance = MilestoneReport.from_json(json)
# print the JSON string representation of the object
print(MilestoneReport.to_json())

# convert the object into a dict
milestone_report_dict = milestone_report_instance.to_dict()
# create an instance of MilestoneReport from a dict
milestone_report_from_dict = MilestoneReport.from_dict(milestone_report_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


