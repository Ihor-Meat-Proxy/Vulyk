# CloseCiRunRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cancelled** | **bool** |  | [optional] 
**message** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.close_ci_run_request import CloseCiRunRequest

# TODO update the JSON string below
json = "{}"
# create an instance of CloseCiRunRequest from a JSON string
close_ci_run_request_instance = CloseCiRunRequest.from_json(json)
# print the JSON string representation of the object
print(CloseCiRunRequest.to_json())

# convert the object into a dict
close_ci_run_request_dict = close_ci_run_request_instance.to_dict()
# create an instance of CloseCiRunRequest from a dict
close_ci_run_request_from_dict = CloseCiRunRequest.from_dict(close_ci_run_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


