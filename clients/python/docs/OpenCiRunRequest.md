# OpenCiRunRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**artifacts** | **object** |  | [optional] 
**automation_repo_id** | **UUID** | Optional linked automation repository (must belong to the project). | [optional] 
**branch** | **str** |  | [optional] 
**cadence** | **str** |  | [optional] 
**campaign** | **str** | Campaign / iteration names (auto-create when ids omitted). | [optional] 
**campaign_id** | **UUID** |  | [optional] 
**commit** | **str** |  | [optional] 
**created_by_name** | **str** |  | [optional] 
**environment** | **object** |  | [optional] 
**external_ref** | **str** | Idempotency key (e.g. &#x60;github:run_id:attempt&#x60;). | [optional] 
**iteration** | **str** |  | [optional] 
**iteration_id** | **UUID** |  | [optional] 
**job_url** | **str** |  | [optional] 
**meta** | **object** |  | [optional] 
**name** | **str** | Display name (fallback for suite_name). | [optional] 
**pipeline_url** | **str** |  | [optional] 
**planned_total** | **int** | Expected case/result count (e.g. Playwright suite size). Stored in &#x60;test_runs.meta.planned_total&#x60; so live progress can use a stable total. | [optional] 
**provider** | **str** | CI provider hint: &#x60;github&#x60;, &#x60;gitlab&#x60;, &#x60;jenkins&#x60;, &#x60;forgejo&#x60;, &#x60;gitea&#x60;, &#x60;woodpecker&#x60;, &#x60;bitbucket&#x60;, &#x60;other&#x60;. | [optional] 
**repo** | **str** | &#x60;owner/repo&#x60; or path. | [optional] 
**start** | **bool** | When true, create as &#x60;in_progress&#x60; instead of &#x60;open&#x60;. | [optional] 
**suite_name** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.open_ci_run_request import OpenCiRunRequest

# TODO update the JSON string below
json = "{}"
# create an instance of OpenCiRunRequest from a JSON string
open_ci_run_request_instance = OpenCiRunRequest.from_json(json)
# print the JSON string representation of the object
print(OpenCiRunRequest.to_json())

# convert the object into a dict
open_ci_run_request_dict = open_ci_run_request_instance.to_dict()
# create an instance of OpenCiRunRequest from a dict
open_ci_run_request_from_dict = OpenCiRunRequest.from_dict(open_ci_run_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


