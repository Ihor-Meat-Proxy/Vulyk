# VersionBackupInfo


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **str** |  | [optional] 
**expires_at** | **str** |  | [optional] 
**from_version** | **str** |  | [optional] 
**id** | **str** |  | 
**in_progress** | **bool** |  | 
**roles** | **List[str]** |  | 
**size_bytes** | **int** |  | 
**to_version** | **str** |  | [optional] 
**version** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.version_backup_info import VersionBackupInfo

# TODO update the JSON string below
json = "{}"
# create an instance of VersionBackupInfo from a JSON string
version_backup_info_instance = VersionBackupInfo.from_json(json)
# print the JSON string representation of the object
print(VersionBackupInfo.to_json())

# convert the object into a dict
version_backup_info_dict = version_backup_info_instance.to_dict()
# create an instance of VersionBackupInfo from a dict
version_backup_info_from_dict = VersionBackupInfo.from_dict(version_backup_info_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


