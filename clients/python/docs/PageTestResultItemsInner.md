# PageTestResultItemsInner


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**assignee** | **str** |  | [optional] 
**case_id** | **UUID** |  | [optional] 
**case_version** | **int** | Case version at the time of execution. | [optional] 
**configuration_id** | **UUID** | Run matrix cell used for this result (#238). Distinct from legacy &#x60;environment&#x60; / &#x60;environment_vars&#x60; TEXT columns. | [optional] 
**configuration_values** | **object** | Snapshot of configuration variable → value at execute time. | [optional] 
**created_at** | **datetime** |  | 
**dataset_row_id** | **UUID** | Dataset row used for this result (#237). Distinct from legacy CI &#x60;dataset&#x60; TEXT. | [optional] 
**dataset_values** | **object** | Snapshot of parameter → value at execute time. | [optional] 
**duration_ms** | **int** |  | [optional] 
**elapsed_ms** | **int** |  | [optional] 
**executed_at** | **datetime** |  | 
**executed_by** | **UUID** | User who recorded this result (nullable for anonymous / CI ingest). | [optional] 
**external_id** | **str** |  | [optional] 
**id** | **UUID** |  | 
**message** | **str** |  | 
**raw** | **object** |  | [optional] 
**run_id** | **UUID** |  | 
**run_item_id** | **UUID** |  | [optional] 
**source** | **str** |  | 
**status** | **str** |  | 

## Example

```python
from vulyk_client.models.page_test_result_items_inner import PageTestResultItemsInner

# TODO update the JSON string below
json = "{}"
# create an instance of PageTestResultItemsInner from a JSON string
page_test_result_items_inner_instance = PageTestResultItemsInner.from_json(json)
# print the JSON string representation of the object
print(PageTestResultItemsInner.to_json())

# convert the object into a dict
page_test_result_items_inner_dict = page_test_result_items_inner_instance.to_dict()
# create an instance of PageTestResultItemsInner from a dict
page_test_result_items_inner_from_dict = PageTestResultItemsInner.from_dict(page_test_result_items_inner_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


