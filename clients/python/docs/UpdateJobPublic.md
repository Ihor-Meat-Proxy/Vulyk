# UpdateJobPublic


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **datetime** |  | 
**finished_at** | **datetime** |  | [optional] 
**id** | **UUID** |  | 
**log_text** | **str** |  | 
**message** | **str** |  | 
**progress** | **int** |  | 
**status** | **str** |  | 
**target_version** | **str** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.update_job_public import UpdateJobPublic

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateJobPublic from a JSON string
update_job_public_instance = UpdateJobPublic.from_json(json)
# print the JSON string representation of the object
print(UpdateJobPublic.to_json())

# convert the object into a dict
update_job_public_dict = update_job_public_instance.to_dict()
# create an instance of UpdateJobPublic from a dict
update_job_public_from_dict = UpdateJobPublic.from_dict(update_job_public_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


