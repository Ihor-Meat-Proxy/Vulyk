# DiffFileEntry


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**additions** | **int** |  | 
**approx_tokens** | **int** | Approximate whitespace-split token count of the patch (0 when patch omitted). | 
**deletions** | **int** |  | 
**patch** | **str** |  | [optional] 
**path** | **str** |  | 
**status** | **str** |  | 

## Example

```python
from vulyk_client.models.diff_file_entry import DiffFileEntry

# TODO update the JSON string below
json = "{}"
# create an instance of DiffFileEntry from a JSON string
diff_file_entry_instance = DiffFileEntry.from_json(json)
# print the JSON string representation of the object
print(DiffFileEntry.to_json())

# convert the object into a dict
diff_file_entry_dict = diff_file_entry_instance.to_dict()
# create an instance of DiffFileEntry from a dict
diff_file_entry_from_dict = DiffFileEntry.from_dict(diff_file_entry_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


