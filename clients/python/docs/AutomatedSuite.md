# AutomatedSuite


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**artifacts** | **object** |  | 
**blocked_count** | **int** |  | 
**ci_provider** | **str** |  | [optional] 
**created_at** | **datetime** |  | 
**created_by_name** | **str** |  | [optional] 
**display_id** | **str** | Human-readable never-reused id from the underlying test run. | [optional] 
**duration_ms** | **int** |  | [optional] 
**environment** | **object** |  | 
**external_ref** | **str** |  | [optional] 
**fail_count** | **int** |  | 
**finished_at** | **datetime** |  | [optional] 
**id** | **UUID** |  | 
**is_sample** | **bool** |  | [optional] 
**iteration_id** | **UUID** |  | [optional] 
**job_url** | **str** |  | [optional] 
**name** | **str** |  | 
**pass_count** | **int** |  | 
**pipeline_url** | **str** |  | [optional] 
**project_id** | **UUID** |  | 
**skip_count** | **int** |  | 
**slug** | **str** | Canonical URL slug from the underlying test run. | [optional] 
**source** | **str** |  | 
**started_at** | **datetime** |  | [optional] 
**status** | **str** |  | 
**suite_name** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.automated_suite import AutomatedSuite

# TODO update the JSON string below
json = "{}"
# create an instance of AutomatedSuite from a JSON string
automated_suite_instance = AutomatedSuite.from_json(json)
# print the JSON string representation of the object
print(AutomatedSuite.to_json())

# convert the object into a dict
automated_suite_dict = automated_suite_instance.to_dict()
# create an instance of AutomatedSuite from a dict
automated_suite_from_dict = AutomatedSuite.from_dict(automated_suite_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


