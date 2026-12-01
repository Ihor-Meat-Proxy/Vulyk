# BackupRun


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**checksum_sha256** | **str** |  | [optional] 
**created_at** | **datetime** |  | 
**destination_id** | **UUID** |  | [optional] 
**duration_ms** | **int** |  | [optional] 
**error** | **str** |  | [optional] 
**finished_at** | **datetime** |  | [optional] 
**id** | **UUID** |  | 
**local_path** | **str** |  | [optional] 
**policy_id** | **UUID** |  | [optional] 
**project_id** | **UUID** |  | [optional] 
**remote_path** | **str** |  | [optional] 
**size_bytes** | **int** |  | 
**started_at** | **datetime** |  | 
**status** | **str** |  | 
**summary** | **object** |  | 
**trigger** | **str** |  | 

## Example

```python
from vulyk_client.models.backup_run import BackupRun

# TODO update the JSON string below
json = "{}"
# create an instance of BackupRun from a JSON string
backup_run_instance = BackupRun.from_json(json)
# print the JSON string representation of the object
print(BackupRun.to_json())

# convert the object into a dict
backup_run_dict = backup_run_instance.to_dict()
# create an instance of BackupRun from a dict
backup_run_from_dict = BackupRun.from_dict(backup_run_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


