# PageTestRun


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[PageTestRunItemsInner]**](PageTestRunItemsInner.md) |  | 
**limit** | **int** |  | 
**offset** | **int** |  | 
**total** | **int** |  | 

## Example

```python
from vulyk_client.models.page_test_run import PageTestRun

# TODO update the JSON string below
json = "{}"
# create an instance of PageTestRun from a JSON string
page_test_run_instance = PageTestRun.from_json(json)
# print the JSON string representation of the object
print(PageTestRun.to_json())

# convert the object into a dict
page_test_run_dict = page_test_run_instance.to_dict()
# create an instance of PageTestRun from a dict
page_test_run_from_dict = PageTestRun.from_dict(page_test_run_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


