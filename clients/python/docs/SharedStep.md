# SharedStep


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **datetime** |  | 
**description** | **str** |  | 
**id** | **UUID** |  | 
**name** | **str** |  | 
**project_id** | **UUID** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.shared_step import SharedStep

# TODO update the JSON string below
json = "{}"
# create an instance of SharedStep from a JSON string
shared_step_instance = SharedStep.from_json(json)
# print the JSON string representation of the object
print(SharedStep.to_json())

# convert the object into a dict
shared_step_dict = shared_step_instance.to_dict()
# create an instance of SharedStep from a dict
shared_step_from_dict = SharedStep.from_dict(shared_step_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


