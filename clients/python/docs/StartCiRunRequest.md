# StartCiRunRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**branch** | **str** |  | [optional] 
**commit** | **str** |  | [optional] 
**job_url** | **str** |  | [optional] 
**pipeline_url** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.start_ci_run_request import StartCiRunRequest

# TODO update the JSON string below
json = "{}"
# create an instance of StartCiRunRequest from a JSON string
start_ci_run_request_instance = StartCiRunRequest.from_json(json)
# print the JSON string representation of the object
print(StartCiRunRequest.to_json())

# convert the object into a dict
start_ci_run_request_dict = start_ci_run_request_instance.to_dict()
# create an instance of StartCiRunRequest from a dict
start_ci_run_request_from_dict = StartCiRunRequest.from_dict(start_ci_run_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


