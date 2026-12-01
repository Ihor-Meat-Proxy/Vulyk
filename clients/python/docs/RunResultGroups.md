# RunResultGroups


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**group_by** | **str** |  | 
**groups** | [**List[RunResultGroup]**](RunResultGroup.md) |  | 

## Example

```python
from vulyk_client.models.run_result_groups import RunResultGroups

# TODO update the JSON string below
json = "{}"
# create an instance of RunResultGroups from a JSON string
run_result_groups_instance = RunResultGroups.from_json(json)
# print the JSON string representation of the object
print(RunResultGroups.to_json())

# convert the object into a dict
run_result_groups_dict = run_result_groups_instance.to_dict()
# create an instance of RunResultGroups from a dict
run_result_groups_from_dict = RunResultGroups.from_dict(run_result_groups_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


