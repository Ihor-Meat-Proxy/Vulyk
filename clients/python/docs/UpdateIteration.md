# UpdateIteration


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cadence** | **str** |  | [optional] 
**campaign_id** | **UUID** |  | [optional] 
**description** | **str** |  | [optional] 
**mode** | **str** |  | [optional] 
**name** | **str** |  | [optional] 
**reference** | **str** |  | [optional] 
**scheduled_end** | **datetime** |  | [optional] 
**scheduled_start** | **datetime** |  | [optional] 
**status** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_iteration import UpdateIteration

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateIteration from a JSON string
update_iteration_instance = UpdateIteration.from_json(json)
# print the JSON string representation of the object
print(UpdateIteration.to_json())

# convert the object into a dict
update_iteration_dict = update_iteration_instance.to_dict()
# create an instance of UpdateIteration from a dict
update_iteration_from_dict = UpdateIteration.from_dict(update_iteration_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


