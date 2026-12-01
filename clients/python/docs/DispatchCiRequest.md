# DispatchCiRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**inputs** | **object** |  | [optional] 
**run_id** | **UUID** | Optional Vulyk run to attach; created automatically when omitted. | [optional] 
**run_name** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.dispatch_ci_request import DispatchCiRequest

# TODO update the JSON string below
json = "{}"
# create an instance of DispatchCiRequest from a JSON string
dispatch_ci_request_instance = DispatchCiRequest.from_json(json)
# print the JSON string representation of the object
print(DispatchCiRequest.to_json())

# convert the object into a dict
dispatch_ci_request_dict = dispatch_ci_request_instance.to_dict()
# create an instance of DispatchCiRequest from a dict
dispatch_ci_request_from_dict = DispatchCiRequest.from_dict(dispatch_ci_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


