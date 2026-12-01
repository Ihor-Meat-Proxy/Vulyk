# TestCaseDetail


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case** | [**TestCase**](TestCase.md) |  | 
**custom_fields** | [**List[CustomFieldValue]**](CustomFieldValue.md) |  | [optional] 
**generation** | [**CaseGenerationSource**](CaseGenerationSource.md) | Present when the case was AI-generated (requirements / diff / chat) (#246/#256). | [optional] 
**steps** | [**List[TestStep]**](TestStep.md) |  | 
**tags** | [**List[Tag]**](Tag.md) |  | [optional] 

## Example

```python
from vulyk_client.models.test_case_detail import TestCaseDetail

# TODO update the JSON string below
json = "{}"
# create an instance of TestCaseDetail from a JSON string
test_case_detail_instance = TestCaseDetail.from_json(json)
# print the JSON string representation of the object
print(TestCaseDetail.to_json())

# convert the object into a dict
test_case_detail_dict = test_case_detail_instance.to_dict()
# create an instance of TestCaseDetail from a dict
test_case_detail_from_dict = TestCaseDetail.from_dict(test_case_detail_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


