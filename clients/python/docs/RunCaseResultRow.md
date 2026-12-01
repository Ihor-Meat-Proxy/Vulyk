# RunCaseResultRow

One case row in a run report (paginated).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**assignee** | **str** |  | [optional] 
**attachment_count** | **int** |  | 
**attachments** | [**List[RunResultAttachment]**](RunResultAttachment.md) |  | 
**case_id** | **UUID** |  | 
**case_key** | **str** |  | 
**case_title** | **str** |  | 
**comment** | **str** |  | 
**comparison** | **str** | &#x60;newly_failing&#x60; | &#x60;fixed&#x60; | &#x60;flaky&#x60; | &#x60;unchanged&#x60; | null | [optional] 
**defect_count** | **int** |  | 
**defects** | [**List[RunResultDefect]**](RunResultDefect.md) |  | 
**duration_ms** | **int** |  | [optional] 
**executed_by_name** | **str** |  | [optional] 
**folder_path** | **str** |  | 
**previous_status** | **str** |  | [optional] 
**priority** | **str** |  | 
**result_id** | **UUID** |  | [optional] 
**run_item_id** | **UUID** |  | [optional] 
**status** | **str** |  | 
**suite_id** | **UUID** |  | [optional] 

## Example

```python
from vulyk_client.models.run_case_result_row import RunCaseResultRow

# TODO update the JSON string below
json = "{}"
# create an instance of RunCaseResultRow from a JSON string
run_case_result_row_instance = RunCaseResultRow.from_json(json)
# print the JSON string representation of the object
print(RunCaseResultRow.to_json())

# convert the object into a dict
run_case_result_row_dict = run_case_result_row_instance.to_dict()
# create an instance of RunCaseResultRow from a dict
run_case_result_row_from_dict = RunCaseResultRow.from_dict(run_case_result_row_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


