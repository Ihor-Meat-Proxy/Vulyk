# PageTestCaseItemsInner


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
from vulyk_client.models.page_test_case_items_inner import PageTestCaseItemsInner

# TODO update the JSON string below
json = "{}"
# create an instance of PageTestCaseItemsInner from a JSON string
page_test_case_items_inner_instance = PageTestCaseItemsInner.from_json(json)
# print the JSON string representation of the object
print(PageTestCaseItemsInner.to_json())

# convert the object into a dict
page_test_case_items_inner_dict = page_test_case_items_inner_instance.to_dict()
# create an instance of PageTestCaseItemsInner from a dict
page_test_case_items_inner_from_dict = PageTestCaseItemsInner.from_dict(page_test_case_items_inner_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


