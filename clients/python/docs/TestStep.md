# TestStep


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** |  | 
**called_case_id** | **UUID** | Call-to-test placeholder: another case in the same project (#236). Stored as one row at save time; expanded into the callee&#39;s steps when executed. | [optional] 
**case_id** | **UUID** |  | 
**data** | **str** |  | 
**expected_result** | **str** |  | 
**id** | **UUID** |  | 
**position** | **int** |  | 
**shared_step_id** | **UUID** | Set when this step was expanded from a shared step library block (#235). | [optional] 

## Example

```python
from vulyk_client.models.test_step import TestStep

# TODO update the JSON string below
json = "{}"
# create an instance of TestStep from a JSON string
test_step_instance = TestStep.from_json(json)
# print the JSON string representation of the object
print(TestStep.to_json())

# convert the object into a dict
test_step_dict = test_step_instance.to_dict()
# create an instance of TestStep from a dict
test_step_from_dict = TestStep.from_dict(test_step_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


