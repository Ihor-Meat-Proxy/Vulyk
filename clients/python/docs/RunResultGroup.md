# RunResultGroup


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**counts** | [**StatusCounts**](StatusCounts.md) |  | 
**key** | **str** |  | 
**label** | **str** |  | 
**pass_rate** | **float** |  | 

## Example

```python
from vulyk_client.models.run_result_group import RunResultGroup

# TODO update the JSON string below
json = "{}"
# create an instance of RunResultGroup from a JSON string
run_result_group_instance = RunResultGroup.from_json(json)
# print the JSON string representation of the object
print(RunResultGroup.to_json())

# convert the object into a dict
run_result_group_dict = run_result_group_instance.to_dict()
# create an instance of RunResultGroup from a dict
run_result_group_from_dict = RunResultGroup.from_dict(run_result_group_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


