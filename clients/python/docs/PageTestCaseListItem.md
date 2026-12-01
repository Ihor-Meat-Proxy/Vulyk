# PageTestCaseListItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[PageTestCaseListItemItemsInner]**](PageTestCaseListItemItemsInner.md) |  | 
**limit** | **int** |  | 
**offset** | **int** |  | 
**total** | **int** |  | 

## Example

```python
from vulyk_client.models.page_test_case_list_item import PageTestCaseListItem

# TODO update the JSON string below
json = "{}"
# create an instance of PageTestCaseListItem from a JSON string
page_test_case_list_item_instance = PageTestCaseListItem.from_json(json)
# print the JSON string representation of the object
print(PageTestCaseListItem.to_json())

# convert the object into a dict
page_test_case_list_item_dict = page_test_case_list_item_instance.to_dict()
# create an instance of PageTestCaseListItem from a dict
page_test_case_list_item_from_dict = PageTestCaseListItem.from_dict(page_test_case_list_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


