# TestResultDetail


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**result** | [**TestResult**](TestResult.md) |  | 
**steps** | [**List[ResultStep]**](ResultStep.md) |  | 

## Example

```python
from vulyk_client.models.test_result_detail import TestResultDetail

# TODO update the JSON string below
json = "{}"
# create an instance of TestResultDetail from a JSON string
test_result_detail_instance = TestResultDetail.from_json(json)
# print the JSON string representation of the object
print(TestResultDetail.to_json())

# convert the object into a dict
test_result_detail_dict = test_result_detail_instance.to_dict()
# create an instance of TestResultDetail from a dict
test_result_detail_from_dict = TestResultDetail.from_dict(test_result_detail_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


