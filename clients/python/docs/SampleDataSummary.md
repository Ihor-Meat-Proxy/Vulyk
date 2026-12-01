# SampleDataSummary

Counts of sample rows currently in the database (for admin UI / remove response).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**campaigns** | **int** |  | 
**cases** | **int** |  | 
**projects** | **int** |  | 
**runs** | **int** |  | 

## Example

```python
from vulyk_client.models.sample_data_summary import SampleDataSummary

# TODO update the JSON string below
json = "{}"
# create an instance of SampleDataSummary from a JSON string
sample_data_summary_instance = SampleDataSummary.from_json(json)
# print the JSON string representation of the object
print(SampleDataSummary.to_json())

# convert the object into a dict
sample_data_summary_dict = sample_data_summary_instance.to_dict()
# create an instance of SampleDataSummary from a dict
sample_data_summary_from_dict = SampleDataSummary.from_dict(sample_data_summary_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


