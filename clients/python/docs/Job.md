# Job


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**attempts** | **int** |  | 
**completed_at** | **datetime** |  | [optional] 
**created_at** | **datetime** |  | 
**id** | **UUID** |  | 
**kind** | **str** |  | 
**last_error** | **str** |  | [optional] 
**locked_at** | **datetime** |  | [optional] 
**locked_by** | **str** |  | [optional] 
**max_attempts** | **int** |  | 
**payload** | **object** |  | 
**result** | **object** |  | [optional] 
**run_at** | **datetime** |  | 
**status** | **str** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.job import Job

# TODO update the JSON string below
json = "{}"
# create an instance of Job from a JSON string
job_instance = Job.from_json(json)
# print the JSON string representation of the object
print(Job.to_json())

# convert the object into a dict
job_dict = job_instance.to_dict()
# create an instance of Job from a dict
job_from_dict = Job.from_dict(job_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


