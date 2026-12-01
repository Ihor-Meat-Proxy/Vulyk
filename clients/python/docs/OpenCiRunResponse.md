# OpenCiRunResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**idempotent** | **bool** | True when an existing run was returned for the same &#x60;external_ref&#x60;. | 
**run** | [**TestRun**](TestRun.md) |  | 

## Example

```python
from vulyk_client.models.open_ci_run_response import OpenCiRunResponse

# TODO update the JSON string below
json = "{}"
# create an instance of OpenCiRunResponse from a JSON string
open_ci_run_response_instance = OpenCiRunResponse.from_json(json)
# print the JSON string representation of the object
print(OpenCiRunResponse.to_json())

# convert the object into a dict
open_ci_run_response_dict = open_ci_run_response_instance.to_dict()
# create an instance of OpenCiRunResponse from a dict
open_ci_run_response_from_dict = OpenCiRunResponse.from_dict(open_ci_run_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


