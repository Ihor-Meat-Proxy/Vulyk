# PageTestCaseListItemItemsInner


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**automated** | **bool** | True when the case has an &#x60;external_key&#x60; (automation / import link) **or** &#x60;last_automation_at&#x60; (CI/ingest has posted results). | [optional] 
**automation_id** | **str** |  | [optional] 
**created_at** | **datetime** |  | 
**custom_fields** | [**List[CustomFieldValue]**](CustomFieldValue.md) | Values for requested custom-field columns (&#x60;cf_ids&#x60; query param). | [optional] 
**description** | **str** |  | 
**external_key** | **str** |  | [optional] 
**folder_name** | **str** | Folder (suite) display name when filed. | [optional] 
**id** | **UUID** |  | 
**key** | **str** |  | 
**last_run_status** | **str** | Latest &#x60;test_results.status&#x60; by executed_at (manual + ingest). Served from denormalized &#x60;test_cases.last_run_status&#x60; (review #11). | [optional] 
**precondition** | **str** |  | 
**priority** | **str** |  | 
**project_id** | **UUID** |  | 
**sort_order** | **int** |  | [optional] 
**status** | **str** |  | 
**suite_id** | **UUID** |  | [optional] 
**tag_names** | **List[str]** | Tag names sorted alphabetically. | [optional] 
**title** | **str** |  | 
**updated_at** | **datetime** |  | 
**version** | **int** |  | 

## Example

```python
from vulyk_client.models.page_test_case_list_item_items_inner import PageTestCaseListItemItemsInner

# TODO update the JSON string below
json = "{}"
# create an instance of PageTestCaseListItemItemsInner from a JSON string
page_test_case_list_item_items_inner_instance = PageTestCaseListItemItemsInner.from_json(json)
# print the JSON string representation of the object
print(PageTestCaseListItemItemsInner.to_json())

# convert the object into a dict
page_test_case_list_item_items_inner_dict = page_test_case_list_item_items_inner_instance.to_dict()
# create an instance of PageTestCaseListItemItemsInner from a dict
page_test_case_list_item_items_inner_from_dict = PageTestCaseListItemItemsInner.from_dict(page_test_case_list_item_items_inner_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


