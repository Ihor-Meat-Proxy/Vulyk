# PageTestResult


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[PageTestResultItemsInner]**](PageTestResultItemsInner.md) |  | 
**limit** | **int** |  | 
**offset** | **int** |  | 
**total** | **int** |  | 

## Example

```python
from vulyk_client.models.page_test_result import PageTestResult

# TODO update the JSON string below
json = "{}"
# create an instance of PageTestResult from a JSON string
page_test_result_instance = PageTestResult.from_json(json)
# print the JSON string representation of the object
print(PageTestResult.to_json())

# convert the object into a dict
page_test_result_dict = page_test_result_instance.to_dict()
# create an instance of PageTestResult from a dict
page_test_result_from_dict = PageTestResult.from_dict(page_test_result_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


