# PageRunItemView


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[PageRunItemViewItemsInner]**](PageRunItemViewItemsInner.md) |  | 
**limit** | **int** |  | 
**offset** | **int** |  | 
**total** | **int** |  | 

## Example

```python
from vulyk_client.models.page_run_item_view import PageRunItemView

# TODO update the JSON string below
json = "{}"
# create an instance of PageRunItemView from a JSON string
page_run_item_view_instance = PageRunItemView.from_json(json)
# print the JSON string representation of the object
print(PageRunItemView.to_json())

# convert the object into a dict
page_run_item_view_dict = page_run_item_view_instance.to_dict()
# create an instance of PageRunItemView from a dict
page_run_item_view_from_dict = PageRunItemView.from_dict(page_run_item_view_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


