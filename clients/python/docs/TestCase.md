# TestCase


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**automation_id** | **str** | Stable automation / CI identifier (unique per project when set). | [optional] 
**created_at** | **datetime** |  | 
**custom_fields** | [**List[CustomFieldValue]**](CustomFieldValue.md) | Populated on list when fields have &#x60;show_in_list&#x60;; empty otherwise. | [optional] 
**description** | **str** |  | 
**external_key** | **str** |  | [optional] 
**id** | **UUID** |  | 
**key** | **str** |  | 
**precondition** | **str** |  | 
**priority** | **str** |  | 
**project_id** | **UUID** |  | 
**sort_order** | **int** |  | [optional] 
**status** | **str** |  | 
**suite_id** | **UUID** |  | [optional] 
**title** | **str** |  | 
**updated_at** | **datetime** |  | 
**version** | **int** |  | 

## Example

```python
from vulyk_client.models.test_case import TestCase

# TODO update the JSON string below
json = "{}"
# create an instance of TestCase from a JSON string
test_case_instance = TestCase.from_json(json)
# print the JSON string representation of the object
print(TestCase.to_json())

# convert the object into a dict
test_case_dict = test_case_instance.to_dict()
# create an instance of TestCase from a dict
test_case_from_dict = TestCase.from_dict(test_case_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


