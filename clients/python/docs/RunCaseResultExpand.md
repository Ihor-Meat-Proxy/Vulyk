# RunCaseResultExpand


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | 
**comment_history** | [**List[RunResultCommentEntry]**](RunResultCommentEntry.md) |  | 
**result_id** | **UUID** |  | [optional] 
**run_item_id** | **UUID** |  | [optional] 
**steps** | [**List[RunResultStepRow]**](RunResultStepRow.md) |  | 

## Example

```python
from vulyk_client.models.run_case_result_expand import RunCaseResultExpand

# TODO update the JSON string below
json = "{}"
# create an instance of RunCaseResultExpand from a JSON string
run_case_result_expand_instance = RunCaseResultExpand.from_json(json)
# print the JSON string representation of the object
print(RunCaseResultExpand.to_json())

# convert the object into a dict
run_case_result_expand_dict = run_case_result_expand_instance.to_dict()
# create an instance of RunCaseResultExpand from a dict
run_case_result_expand_from_dict = RunCaseResultExpand.from_dict(run_case_result_expand_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


