# CreateResultStep


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** |  | [optional] 
**actual_result** | **str** |  | [optional] 
**comment** | **str** |  | [optional] 
**expected_result** | **str** |  | [optional] 
**position** | **int** |  | 
**status** | **str** |  | 
**step_id** | **UUID** |  | [optional] 

## Example

```python
from vulyk_client.models.create_result_step import CreateResultStep

# TODO update the JSON string below
json = "{}"
# create an instance of CreateResultStep from a JSON string
create_result_step_instance = CreateResultStep.from_json(json)
# print the JSON string representation of the object
print(CreateResultStep.to_json())

# convert the object into a dict
create_result_step_dict = create_result_step_instance.to_dict()
# create an instance of CreateResultStep from a dict
create_result_step_from_dict = CreateResultStep.from_dict(create_result_step_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


