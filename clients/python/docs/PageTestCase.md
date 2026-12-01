# PageTestCase


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[PageTestCaseItemsInner]**](PageTestCaseItemsInner.md) |  | 
**limit** | **int** |  | 
**offset** | **int** |  | 
**total** | **int** |  | 

## Example

```python
from vulyk_client.models.page_test_case import PageTestCase

# TODO update the JSON string below
json = "{}"
# create an instance of PageTestCase from a JSON string
page_test_case_instance = PageTestCase.from_json(json)
# print the JSON string representation of the object
print(PageTestCase.to_json())

# convert the object into a dict
page_test_case_dict = page_test_case_instance.to_dict()
# create an instance of PageTestCase from a dict
page_test_case_from_dict = PageTestCase.from_dict(page_test_case_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


