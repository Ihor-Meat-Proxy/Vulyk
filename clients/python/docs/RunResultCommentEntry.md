# RunResultCommentEntry


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**executed_at** | **datetime** |  | 
**executed_by_name** | **str** |  | [optional] 
**message** | **str** |  | 
**result_id** | **UUID** |  | 
**status** | **str** |  | 

## Example

```python
from vulyk_client.models.run_result_comment_entry import RunResultCommentEntry

# TODO update the JSON string below
json = "{}"
# create an instance of RunResultCommentEntry from a JSON string
run_result_comment_entry_instance = RunResultCommentEntry.from_json(json)
# print the JSON string representation of the object
print(RunResultCommentEntry.to_json())

# convert the object into a dict
run_result_comment_entry_dict = run_result_comment_entry_instance.to_dict()
# create an instance of RunResultCommentEntry from a dict
run_result_comment_entry_from_dict = RunResultCommentEntry.from_dict(run_result_comment_entry_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


