# CreateIteration


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cadence** | **str** |  | [optional] 
**case_ids** | **List[UUID]** | Optional case ids to assign into the iteration. | [optional] 
**description** | **str** |  | [optional] 
**mode** | **str** |  | [optional] 
**name** | **str** |  | 
**reference** | **str** |  | [optional] 
**scheduled_end** | **datetime** |  | [optional] 
**scheduled_start** | **datetime** |  | [optional] 
**status** | **str** |  | [optional] 
**suite_ids** | **List[UUID]** | Optional suite ids — all cases in those suites are assigned. | [optional] 

## Example

```python
from vulyk_client.models.create_iteration import CreateIteration

# TODO update the JSON string below
json = "{}"
# create an instance of CreateIteration from a JSON string
create_iteration_instance = CreateIteration.from_json(json)
# print the JSON string representation of the object
print(CreateIteration.to_json())

# convert the object into a dict
create_iteration_dict = create_iteration_instance.to_dict()
# create an instance of CreateIteration from a dict
create_iteration_from_dict = CreateIteration.from_dict(create_iteration_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


