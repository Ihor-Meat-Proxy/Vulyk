# PageSuiteResultRowItemsInner


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**attachment_count** | **int** |  | 
**case_id** | **UUID** |  | [optional] 
**case_key** | **str** |  | [optional] 
**case_title** | **str** |  | [optional] 
**dataset** | **str** |  | [optional] 
**duration_ms** | **int** |  | [optional] 
**environment** | **str** |  | [optional] 
**environment_vars** | **object** |  | 
**executed_at** | **datetime** |  | 
**external_id** | **str** |  | [optional] 
**message** | **str** |  | 
**result_id** | **UUID** |  | 
**status** | **str** |  | 

## Example

```python
from vulyk_client.models.page_suite_result_row_items_inner import PageSuiteResultRowItemsInner

# TODO update the JSON string below
json = "{}"
# create an instance of PageSuiteResultRowItemsInner from a JSON string
page_suite_result_row_items_inner_instance = PageSuiteResultRowItemsInner.from_json(json)
# print the JSON string representation of the object
print(PageSuiteResultRowItemsInner.to_json())

# convert the object into a dict
page_suite_result_row_items_inner_dict = page_suite_result_row_items_inner_instance.to_dict()
# create an instance of PageSuiteResultRowItemsInner from a dict
page_suite_result_row_items_inner_from_dict = PageSuiteResultRowItemsInner.from_dict(page_suite_result_row_items_inner_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


