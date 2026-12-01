# BootstrapRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**display_name** | **str** |  | 
**email** | **str** |  | 
**password** | **str** |  | 

## Example

```python
from vulyk_client.models.bootstrap_request import BootstrapRequest

# TODO update the JSON string below
json = "{}"
# create an instance of BootstrapRequest from a JSON string
bootstrap_request_instance = BootstrapRequest.from_json(json)
# print the JSON string representation of the object
print(BootstrapRequest.to_json())

# convert the object into a dict
bootstrap_request_dict = bootstrap_request_instance.to_dict()
# create an instance of BootstrapRequest from a dict
bootstrap_request_from_dict = BootstrapRequest.from_dict(bootstrap_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


