# SampleProjectInfo


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **UUID** |  | 
**key** | **str** |  | 
**name** | **str** |  | 

## Example

```python
from vulyk_client.models.sample_project_info import SampleProjectInfo

# TODO update the JSON string below
json = "{}"
# create an instance of SampleProjectInfo from a JSON string
sample_project_info_instance = SampleProjectInfo.from_json(json)
# print the JSON string representation of the object
print(SampleProjectInfo.to_json())

# convert the object into a dict
sample_project_info_dict = sample_project_info_instance.to_dict()
# create an instance of SampleProjectInfo from a dict
sample_project_info_from_dict = SampleProjectInfo.from_dict(sample_project_info_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


