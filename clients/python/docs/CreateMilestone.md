# CreateMilestone


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **str** |  | [optional] 
**end_date** | **date** |  | [optional] 
**kind** | **str** |  | [optional] 
**name** | **str** |  | 
**start_date** | **date** |  | [optional] 
**status** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.create_milestone import CreateMilestone

# TODO update the JSON string below
json = "{}"
# create an instance of CreateMilestone from a JSON string
create_milestone_instance = CreateMilestone.from_json(json)
# print the JSON string representation of the object
print(CreateMilestone.to_json())

# convert the object into a dict
create_milestone_dict = create_milestone_instance.to_dict()
# create an instance of CreateMilestone from a dict
create_milestone_from_dict = CreateMilestone.from_dict(create_milestone_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


