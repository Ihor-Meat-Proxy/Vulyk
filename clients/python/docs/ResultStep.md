# ResultStep


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** |  | 
**actual_result** | **str** |  | 
**comment** | **str** |  | 
**expected_result** | **str** |  | 
**id** | **UUID** |  | 
**position** | **int** |  | 
**result_id** | **UUID** |  | 
**status** | **str** |  | 
**step_id** | **UUID** |  | [optional] 

## Example

```python
from vulyk_client.models.result_step import ResultStep

# TODO update the JSON string below
json = "{}"
# create an instance of ResultStep from a JSON string
result_step_instance = ResultStep.from_json(json)
# print the JSON string representation of the object
print(ResultStep.to_json())

# convert the object into a dict
result_step_dict = result_step_instance.to_dict()
# create an instance of ResultStep from a dict
result_step_from_dict = ResultStep.from_dict(result_step_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


