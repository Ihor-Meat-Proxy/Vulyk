# SharedStepSummary

List row: shared step plus the number of distinct cases that reference it.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **datetime** |  | 
**description** | **str** |  | 
**id** | **UUID** |  | 
**line_count** | **int** |  | 
**name** | **str** |  | 
**project_id** | **UUID** |  | 
**updated_at** | **datetime** |  | 
**usage_count** | **int** |  | 

## Example

```python
from vulyk_client.models.shared_step_summary import SharedStepSummary

# TODO update the JSON string below
json = "{}"
# create an instance of SharedStepSummary from a JSON string
shared_step_summary_instance = SharedStepSummary.from_json(json)
# print the JSON string representation of the object
print(SharedStepSummary.to_json())

# convert the object into a dict
shared_step_summary_dict = shared_step_summary_instance.to_dict()
# create an instance of SharedStepSummary from a dict
shared_step_summary_from_dict = SharedStepSummary.from_dict(shared_step_summary_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


