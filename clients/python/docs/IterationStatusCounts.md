# IterationStatusCounts


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**blocked** | **int** |  | 
**failed** | **int** |  | 
**passed** | **int** |  | 
**ready** | **int** |  | 
**running** | **int** |  | 
**skipped** | **int** |  | 
**total** | **int** |  | 
**untestable** | **int** |  | 

## Example

```python
from vulyk_client.models.iteration_status_counts import IterationStatusCounts

# TODO update the JSON string below
json = "{}"
# create an instance of IterationStatusCounts from a JSON string
iteration_status_counts_instance = IterationStatusCounts.from_json(json)
# print the JSON string representation of the object
print(IterationStatusCounts.to_json())

# convert the object into a dict
iteration_status_counts_dict = iteration_status_counts_instance.to_dict()
# create an instance of IterationStatusCounts from a dict
iteration_status_counts_from_dict = IterationStatusCounts.from_dict(iteration_status_counts_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


