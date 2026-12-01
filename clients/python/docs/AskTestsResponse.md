# AskTestsResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**answer** | **str** |  | 
**model** | **str** |  | 
**provider** | **str** |  | 

## Example

```python
from vulyk_client.models.ask_tests_response import AskTestsResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AskTestsResponse from a JSON string
ask_tests_response_instance = AskTestsResponse.from_json(json)
# print the JSON string representation of the object
print(AskTestsResponse.to_json())

# convert the object into a dict
ask_tests_response_dict = ask_tests_response_instance.to_dict()
# create an instance of AskTestsResponse from a dict
ask_tests_response_from_dict = AskTestsResponse.from_dict(ask_tests_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


