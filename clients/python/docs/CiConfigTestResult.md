# CiConfigTestResult


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**message** | **str** |  | 
**ok** | **bool** |  | 

## Example

```python
from vulyk_client.models.ci_config_test_result import CiConfigTestResult

# TODO update the JSON string below
json = "{}"
# create an instance of CiConfigTestResult from a JSON string
ci_config_test_result_instance = CiConfigTestResult.from_json(json)
# print the JSON string representation of the object
print(CiConfigTestResult.to_json())

# convert the object into a dict
ci_config_test_result_dict = ci_config_test_result_instance.to_dict()
# create an instance of CiConfigTestResult from a dict
ci_config_test_result_from_dict = CiConfigTestResult.from_dict(ci_config_test_result_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


