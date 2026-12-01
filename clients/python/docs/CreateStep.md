# CreateStep


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** |  | [optional] 
**called_case_id** | **UUID** | Call another case in the same project (#236). Stores one placeholder row; &#x60;action&#x60; / &#x60;expected_result&#x60; / &#x60;data&#x60; are ignored. Mutually exclusive with &#x60;shared_step_id&#x60;. Expansion (max depth 5, cycle detection) runs at execute time. | [optional] 
**data** | **str** |  | [optional] 
**expected_result** | **str** |  | [optional] 
**shared_step_id** | **UUID** | Reference a shared step in the same project. The step is expanded into one case step per shared step line; &#x60;action&#x60; / &#x60;expected_result&#x60; / &#x60;data&#x60; are ignored. Consecutive entries with the same id expand once (safe to echo fetched steps). | [optional] 

## Example

```python
from vulyk_client.models.create_step import CreateStep

# TODO update the JSON string below
json = "{}"
# create an instance of CreateStep from a JSON string
create_step_instance = CreateStep.from_json(json)
# print the JSON string representation of the object
print(CreateStep.to_json())

# convert the object into a dict
create_step_dict = create_step_instance.to_dict()
# create an instance of CreateStep from a dict
create_step_from_dict = CreateStep.from_dict(create_step_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


