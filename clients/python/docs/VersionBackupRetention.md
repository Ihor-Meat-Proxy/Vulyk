# VersionBackupRetention


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**rollback_days** | **int** |  | 
**version_count** | **int** |  | 

## Example

```python
from vulyk_client.models.version_backup_retention import VersionBackupRetention

# TODO update the JSON string below
json = "{}"
# create an instance of VersionBackupRetention from a JSON string
version_backup_retention_instance = VersionBackupRetention.from_json(json)
# print the JSON string representation of the object
print(VersionBackupRetention.to_json())

# convert the object into a dict
version_backup_retention_dict = version_backup_retention_instance.to_dict()
# create an instance of VersionBackupRetention from a dict
version_backup_retention_from_dict = VersionBackupRetention.from_dict(version_backup_retention_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


