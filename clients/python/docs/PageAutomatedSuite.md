# PageAutomatedSuite


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[PageAutomatedSuiteItemsInner]**](PageAutomatedSuiteItemsInner.md) |  | 
**limit** | **int** |  | 
**offset** | **int** |  | 
**total** | **int** |  | 

## Example

```python
from vulyk_client.models.page_automated_suite import PageAutomatedSuite

# TODO update the JSON string below
json = "{}"
# create an instance of PageAutomatedSuite from a JSON string
page_automated_suite_instance = PageAutomatedSuite.from_json(json)
# print the JSON string representation of the object
print(PageAutomatedSuite.to_json())

# convert the object into a dict
page_automated_suite_dict = page_automated_suite_instance.to_dict()
# create an instance of PageAutomatedSuite from a dict
page_automated_suite_from_dict = PageAutomatedSuite.from_dict(page_automated_suite_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


