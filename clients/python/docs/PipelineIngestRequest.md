# PipelineIngestRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**artifacts** | **object** | Artifact links: Playwright HTML report, trace, video, logs, etc. | [optional] 
**async_mode** | **bool** |  | [optional] 
**branch** | **str** |  | [optional] 
**cadence** | **str** |  | [optional] 
**campaign** | **str** | Campaign name (created if missing). Defaults to \&quot;CI\&quot;. | [optional] 
**commit** | **str** |  | [optional] 
**content** | **str** |  | 
**created_by_name** | **str** | CI bot / token / actor name shown in the suites table. | [optional] 
**dry_run** | **bool** | When true, report cases that would be auto-created without persisting creates. | [optional] 
**environment** | **object** |  | [optional] 
**external_ref** | **str** |  | [optional] 
**format** | **str** | &#x60;junit&#x60;, &#x60;vulyk_json&#x60;, &#x60;playwright_json&#x60;, or &#x60;pytest_json&#x60;. | 
**iteration** | **str** | Iteration name (created if missing). Defaults to pipeline/ref name. | [optional] 
**iteration_reference** | **str** |  | [optional] 
**pipeline_url** | **str** | Clickable pipeline URL stored on the suite run. | [optional] 
**provider** | **str** | CI provider hint (&#x60;github&#x60;, &#x60;gitlab&#x60;, &#x60;jenkins&#x60;, …) for readable run ids / badges. | [optional] 
**repo** | **str** |  | [optional] 
**run_name** | **str** | Display name for the automated suite / run. | [optional] 
**source** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.pipeline_ingest_request import PipelineIngestRequest

# TODO update the JSON string below
json = "{}"
# create an instance of PipelineIngestRequest from a JSON string
pipeline_ingest_request_instance = PipelineIngestRequest.from_json(json)
# print the JSON string representation of the object
print(PipelineIngestRequest.to_json())

# convert the object into a dict
pipeline_ingest_request_dict = pipeline_ingest_request_instance.to_dict()
# create an instance of PipelineIngestRequest from a dict
pipeline_ingest_request_from_dict = PipelineIngestRequest.from_dict(pipeline_ingest_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


