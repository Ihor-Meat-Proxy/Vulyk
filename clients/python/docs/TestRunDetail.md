# TestRunDetail


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[RunItemView]**](RunItemView.md) |  | 
**progress** | [**RunProgress**](RunProgress.md) |  | 
**run** | [**TestRun**](TestRun.md) |  | 

## Example

```python
from vulyk_client.models.test_run_detail import TestRunDetail

# TODO update the JSON string below
json = "{}"
# create an instance of TestRunDetail from a JSON string
test_run_detail_instance = TestRunDetail.from_json(json)
# print the JSON string representation of the object
print(TestRunDetail.to_json())

# convert the object into a dict
test_run_detail_dict = test_run_detail_instance.to_dict()
# create an instance of TestRunDetail from a dict
test_run_detail_from_dict = TestRunDetail.from_dict(test_run_detail_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


