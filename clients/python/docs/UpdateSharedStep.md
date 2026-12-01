# UpdateSharedStep

Partial update. When `lines` is present, all existing lines are replaced.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **str** |  | [optional] 
**lines** | [**List[CreateSharedStepLine]**](CreateSharedStepLine.md) |  | [optional] 
**name** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_shared_step import UpdateSharedStep

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateSharedStep from a JSON string
update_shared_step_instance = UpdateSharedStep.from_json(json)
# print the JSON string representation of the object
print(UpdateSharedStep.to_json())

# convert the object into a dict
update_shared_step_dict = update_shared_step_instance.to_dict()
# create an instance of UpdateSharedStep from a dict
update_shared_step_from_dict = UpdateSharedStep.from_dict(update_shared_step_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


