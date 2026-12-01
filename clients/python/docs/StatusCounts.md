# StatusCounts


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**blocked** | **int** |  | 
**error** | **int** |  | 
**failed** | **int** |  | 
**other** | **int** |  | 
**passed** | **int** |  | 
**retest** | **int** |  | 
**skipped** | **int** |  | 
**total** | **int** |  | 
**untested** | **int** |  | 

## Example

```python
from vulyk_client.models.status_counts import StatusCounts

# TODO update the JSON string below
json = "{}"
# create an instance of StatusCounts from a JSON string
status_counts_instance = StatusCounts.from_json(json)
# print the JSON string representation of the object
print(StatusCounts.to_json())

# convert the object into a dict
status_counts_dict = status_counts_instance.to_dict()
# create an instance of StatusCounts from a dict
status_counts_from_dict = StatusCounts.from_dict(status_counts_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


