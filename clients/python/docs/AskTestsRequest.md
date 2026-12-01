# AskTestsRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_ids** | **List[UUID]** |  | [optional] 
**config_id** | **UUID** |  | [optional] 
**question** | **str** |  | 

## Example

```python
from vulyk_client.models.ask_tests_request import AskTestsRequest

# TODO update the JSON string below
json = "{}"
# create an instance of AskTestsRequest from a JSON string
ask_tests_request_instance = AskTestsRequest.from_json(json)
# print the JSON string representation of the object
print(AskTestsRequest.to_json())

# convert the object into a dict
ask_tests_request_dict = ask_tests_request_instance.to_dict()
# create an instance of AskTestsRequest from a dict
ask_tests_request_from_dict = AskTestsRequest.from_dict(ask_tests_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


