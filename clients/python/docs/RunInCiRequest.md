# RunInCiRequest

Trigger a GitHub workflow_dispatch for selected cases / a prior suite.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_ids** | **List[UUID]** | Case UUIDs to include (keys resolved server-side). | [optional] 
**case_keys** | **List[str]** | Explicit case keys (merged with resolved ids). | [optional] 
**repo_id** | **UUID** | Automation repo that holds the Actions write token + workflow settings. | [optional] 
**run_name** | **str** |  | [optional] 
**source_run_id** | **UUID** | Re-run cases from an existing suite/run. | [optional] 

## Example

```python
from vulyk_client.models.run_in_ci_request import RunInCiRequest

# TODO update the JSON string below
json = "{}"
# create an instance of RunInCiRequest from a JSON string
run_in_ci_request_instance = RunInCiRequest.from_json(json)
# print the JSON string representation of the object
print(RunInCiRequest.to_json())

# convert the object into a dict
run_in_ci_request_dict = run_in_ci_request_instance.to_dict()
# create an instance of RunInCiRequest from a dict
run_in_ci_request_from_dict = RunInCiRequest.from_dict(run_in_ci_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


