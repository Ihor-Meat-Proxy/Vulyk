# SampleDataStatus


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**present** | **bool** |  | 
**projects** | [**List[SampleProjectInfo]**](SampleProjectInfo.md) |  | 
**summary** | [**SampleDataSummary**](SampleDataSummary.md) |  | 

## Example

```python
from vulyk_client.models.sample_data_status import SampleDataStatus

# TODO update the JSON string below
json = "{}"
# create an instance of SampleDataStatus from a JSON string
sample_data_status_instance = SampleDataStatus.from_json(json)
# print the JSON string representation of the object
print(SampleDataStatus.to_json())

# convert the object into a dict
sample_data_status_dict = sample_data_status_instance.to_dict()
# create an instance of SampleDataStatus from a dict
sample_data_status_from_dict = SampleDataStatus.from_dict(sample_data_status_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


