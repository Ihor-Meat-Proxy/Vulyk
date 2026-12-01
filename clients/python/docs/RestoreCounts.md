# RestoreCounts


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**attachments_create** | **int** |  | 
**cases_create** | **int** |  | 
**cases_skip** | **int** |  | 
**cases_update** | **int** |  | 
**custom_fields_create** | **int** |  | 
**folders_create** | **int** |  | 
**requirements_create** | **int** |  | 
**requirements_skip** | **int** |  | 
**requirements_update** | **int** |  | 
**tags_create** | **int** |  | 
**tombstones_create** | **int** |  | 

## Example

```python
from vulyk_client.models.restore_counts import RestoreCounts

# TODO update the JSON string below
json = "{}"
# create an instance of RestoreCounts from a JSON string
restore_counts_instance = RestoreCounts.from_json(json)
# print the JSON string representation of the object
print(RestoreCounts.to_json())

# convert the object into a dict
restore_counts_dict = restore_counts_instance.to_dict()
# create an instance of RestoreCounts from a dict
restore_counts_from_dict = RestoreCounts.from_dict(restore_counts_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


