# RunResultStepRow


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** |  | 
**actual_result** | **str** |  | 
**comment** | **str** |  | 
**expected_result** | **str** |  | 
**position** | **int** |  | 
**status** | **str** |  | 

## Example

```python
from vulyk_client.models.run_result_step_row import RunResultStepRow

# TODO update the JSON string below
json = "{}"
# create an instance of RunResultStepRow from a JSON string
run_result_step_row_instance = RunResultStepRow.from_json(json)
# print the JSON string representation of the object
print(RunResultStepRow.to_json())

# convert the object into a dict
run_result_step_row_dict = run_result_step_row_instance.to_dict()
# create an instance of RunResultStepRow from a dict
run_result_step_row_from_dict = RunResultStepRow.from_dict(run_result_step_row_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


