# VersionBackupList


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[VersionBackupInfo]**](VersionBackupInfo.md) |  | 
**retention** | [**VersionBackupRetention**](VersionBackupRetention.md) |  | 
**rollback** | [**RollbackPointInfo**](RollbackPointInfo.md) |  | [optional] 

## Example

```python
from vulyk_client.models.version_backup_list import VersionBackupList

# TODO update the JSON string below
json = "{}"
# create an instance of VersionBackupList from a JSON string
version_backup_list_instance = VersionBackupList.from_json(json)
# print the JSON string representation of the object
print(VersionBackupList.to_json())

# convert the object into a dict
version_backup_list_dict = version_backup_list_instance.to_dict()
# create an instance of VersionBackupList from a dict
version_backup_list_from_dict = VersionBackupList.from_dict(version_backup_list_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


