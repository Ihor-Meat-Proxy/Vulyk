# PageRunItemViewItemsInner


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_key** | **str** |  | 
**case_priority** | **str** |  | 
**case_title** | **str** |  | 
**item** | [**RunItem**](RunItem.md) |  | 

## Example

```python
from vulyk_client.models.page_run_item_view_items_inner import PageRunItemViewItemsInner

# TODO update the JSON string below
json = "{}"
# create an instance of PageRunItemViewItemsInner from a JSON string
page_run_item_view_items_inner_instance = PageRunItemViewItemsInner.from_json(json)
# print the JSON string representation of the object
print(PageRunItemViewItemsInner.to_json())

# convert the object into a dict
page_run_item_view_items_inner_dict = page_run_item_view_items_inner_instance.to_dict()
# create an instance of PageRunItemViewItemsInner from a dict
page_run_item_view_items_inner_from_dict = PageRunItemViewItemsInner.from_dict(page_run_item_view_items_inner_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


