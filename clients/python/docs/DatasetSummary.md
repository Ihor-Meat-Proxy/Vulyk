# DatasetSummary

List row: dataset plus parameter/row counts and case usage.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **datetime** |  | 
**description** | **str** |  | 
**id** | **UUID** |  | 
**name** | **str** |  | 
**parameter_count** | **int** |  | 
**project_id** | **UUID** |  | 
**row_count** | **int** |  | 
**updated_at** | **datetime** |  | 
**usage_count** | **int** |  | 

## Example

```python
from vulyk_client.models.dataset_summary import DatasetSummary

# TODO update the JSON string below
json = "{}"
# create an instance of DatasetSummary from a JSON string
dataset_summary_instance = DatasetSummary.from_json(json)
# print the JSON string representation of the object
print(DatasetSummary.to_json())

# convert the object into a dict
dataset_summary_dict = dataset_summary_instance.to_dict()
# create an instance of DatasetSummary from a dict
dataset_summary_from_dict = DatasetSummary.from_dict(dataset_summary_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


