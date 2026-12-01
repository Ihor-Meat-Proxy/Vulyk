# FileChecksum


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**path** | **str** |  | 
**sha256** | **str** |  | 
**size_bytes** | **int** |  | 

## Example

```python
from vulyk_client.models.file_checksum import FileChecksum

# TODO update the JSON string below
json = "{}"
# create an instance of FileChecksum from a JSON string
file_checksum_instance = FileChecksum.from_json(json)
# print the JSON string representation of the object
print(FileChecksum.to_json())

# convert the object into a dict
file_checksum_dict = file_checksum_instance.to_dict()
# create an instance of FileChecksum from a dict
file_checksum_from_dict = FileChecksum.from_dict(file_checksum_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


