# RunResultDefect


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**external_key** | **str** |  | [optional] 
**external_url** | **str** |  | 
**id** | **UUID** |  | 
**status** | **str** |  | 
**title** | **str** |  | 

## Example

```python
from vulyk_client.models.run_result_defect import RunResultDefect

# TODO update the JSON string below
json = "{}"
# create an instance of RunResultDefect from a JSON string
run_result_defect_instance = RunResultDefect.from_json(json)
# print the JSON string representation of the object
print(RunResultDefect.to_json())

# convert the object into a dict
run_result_defect_dict = run_result_defect_instance.to_dict()
# create an instance of RunResultDefect from a dict
run_result_defect_from_dict = RunResultDefect.from_dict(run_result_defect_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


