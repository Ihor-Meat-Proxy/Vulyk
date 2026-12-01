# RunSummaryReport


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**counts** | [**StatusCounts**](StatusCounts.md) |  | 
**finished_at** | **datetime** |  | [optional] 
**name** | **str** |  | 
**pass_rate** | **float** |  | 
**project_id** | **UUID** |  | 
**run_id** | **UUID** |  | 
**started_at** | **datetime** |  | [optional] 
**status** | **str** |  | 

## Example

```python
from vulyk_client.models.run_summary_report import RunSummaryReport

# TODO update the JSON string below
json = "{}"
# create an instance of RunSummaryReport from a JSON string
run_summary_report_instance = RunSummaryReport.from_json(json)
# print the JSON string representation of the object
print(RunSummaryReport.to_json())

# convert the object into a dict
run_summary_report_dict = run_summary_report_instance.to_dict()
# create an instance of RunSummaryReport from a dict
run_summary_report_from_dict = RunSummaryReport.from_dict(run_summary_report_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


