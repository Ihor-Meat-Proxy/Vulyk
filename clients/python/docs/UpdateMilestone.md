# UpdateMilestone


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **str** |  | [optional] 
**end_date** | **date** |  | [optional] 
**kind** | **str** |  | [optional] 
**name** | **str** |  | [optional] 
**start_date** | **date** |  | [optional] 
**status** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_milestone import UpdateMilestone

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateMilestone from a JSON string
update_milestone_instance = UpdateMilestone.from_json(json)
# print the JSON string representation of the object
print(UpdateMilestone.to_json())

# convert the object into a dict
update_milestone_dict = update_milestone_instance.to_dict()
# create an instance of UpdateMilestone from a dict
update_milestone_from_dict = UpdateMilestone.from_dict(update_milestone_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


