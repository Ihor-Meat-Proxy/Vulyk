# UpdateJobList


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[UpdateJobPublic]**](UpdateJobPublic.md) |  | 

## Example

```python
from vulyk_client.models.update_job_list import UpdateJobList

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateJobList from a JSON string
update_job_list_instance = UpdateJobList.from_json(json)
# print the JSON string representation of the object
print(UpdateJobList.to_json())

# convert the object into a dict
update_job_list_dict = update_job_list_instance.to_dict()
# create an instance of UpdateJobList from a dict
update_job_list_from_dict = UpdateJobList.from_dict(update_job_list_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


