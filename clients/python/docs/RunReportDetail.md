# RunReportDetail

Detailed run header for the reports drill-down view.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**artifacts** | **object** |  | 
**branch** | **str** |  | [optional] 
**commit** | **str** |  | [optional] 
**counts** | [**StatusCounts**](StatusCounts.md) |  | 
**created_by_name** | **str** |  | [optional] 
**description** | **str** |  | 
**duration_ms** | **int** |  | [optional] 
**environment** | **object** |  | 
**environment_label** | **str** |  | [optional] 
**external_ref** | **str** |  | [optional] 
**finished_at** | **datetime** |  | [optional] 
**meta** | **object** |  | 
**name** | **str** |  | 
**pass_rate** | **float** |  | 
**pipeline_url** | **str** |  | [optional] 
**project_id** | **UUID** |  | 
**run_id** | **UUID** |  | 
**source** | **str** | Raw source (&#x60;manual&#x60;, &#x60;ci&#x60;, &#x60;junit&#x60;, &#x60;api&#x60;, …). | 
**source_kind** | **str** | Coarse kind for UI: &#x60;manual&#x60; | &#x60;automated&#x60; | &#x60;ci&#x60;. | 
**started_at** | **datetime** |  | [optional] 
**status** | **str** |  | 

## Example

```python
from vulyk_client.models.run_report_detail import RunReportDetail

# TODO update the JSON string below
json = "{}"
# create an instance of RunReportDetail from a JSON string
run_report_detail_instance = RunReportDetail.from_json(json)
# print the JSON string representation of the object
print(RunReportDetail.to_json())

# convert the object into a dict
run_report_detail_dict = run_report_detail_instance.to_dict()
# create an instance of RunReportDetail from a dict
run_report_detail_from_dict = RunReportDetail.from_dict(run_report_detail_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


