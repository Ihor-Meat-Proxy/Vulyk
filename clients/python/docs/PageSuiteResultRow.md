# PageSuiteResultRow


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[PageSuiteResultRowItemsInner]**](PageSuiteResultRowItemsInner.md) |  | 
**limit** | **int** |  | 
**offset** | **int** |  | 
**total** | **int** |  | 

## Example

```python
from vulyk_client.models.page_suite_result_row import PageSuiteResultRow

# TODO update the JSON string below
json = "{}"
# create an instance of PageSuiteResultRow from a JSON string
page_suite_result_row_instance = PageSuiteResultRow.from_json(json)
# print the JSON string representation of the object
print(PageSuiteResultRow.to_json())

# convert the object into a dict
page_suite_result_row_dict = page_suite_result_row_instance.to_dict()
# create an instance of PageSuiteResultRow from a dict
page_suite_result_row_from_dict = PageSuiteResultRow.from_dict(page_suite_result_row_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


