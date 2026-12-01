# PipelineIngestResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**auto_created_cases** | [**List[AutoCreatedCaseSummary]**](AutoCreatedCaseSummary.md) |  | [optional] 
**campaign_id** | **UUID** |  | 
**dry_run** | **bool** |  | [optional] 
**inserted** | **int** |  | 
**iteration_id** | **UUID** |  | 
**job_id** | **UUID** |  | [optional] 
**parsed** | **int** |  | 
**run_id** | **UUID** |  | 
**unmatched_case_keys** | **List[str]** |  | 
**updated** | **int** |  | 

## Example

```python
from vulyk_client.models.pipeline_ingest_response import PipelineIngestResponse

# TODO update the JSON string below
json = "{}"
# create an instance of PipelineIngestResponse from a JSON string
pipeline_ingest_response_instance = PipelineIngestResponse.from_json(json)
# print the JSON string representation of the object
print(PipelineIngestResponse.to_json())

# convert the object into a dict
pipeline_ingest_response_dict = pipeline_ingest_response_instance.to_dict()
# create an instance of PipelineIngestResponse from a dict
pipeline_ingest_response_from_dict = PipelineIngestResponse.from_dict(pipeline_ingest_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


