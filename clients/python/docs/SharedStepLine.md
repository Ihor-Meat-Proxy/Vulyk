# SharedStepLine


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** |  | 
**data** | **str** |  | 
**expected_result** | **str** |  | 
**id** | **UUID** |  | 
**position** | **int** |  | 
**shared_step_id** | **UUID** |  | 

## Example

```python
from vulyk_client.models.shared_step_line import SharedStepLine

# TODO update the JSON string below
json = "{}"
# create an instance of SharedStepLine from a JSON string
shared_step_line_instance = SharedStepLine.from_json(json)
# print the JSON string representation of the object
print(SharedStepLine.to_json())

# convert the object into a dict
shared_step_line_dict = shared_step_line_instance.to_dict()
# create an instance of SharedStepLine from a dict
shared_step_line_from_dict = SharedStepLine.from_dict(shared_step_line_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


