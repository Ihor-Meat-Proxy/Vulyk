# BackupPolicy


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **datetime** |  | 
**debounce_minutes** | **int** |  | 
**destination_id** | **UUID** |  | 
**enabled** | **bool** |  | 
**id** | **UUID** |  | 
**include_attachments** | **bool** |  | 
**last_scheduled_at** | **datetime** |  | [optional] 
**pack_mode** | **str** |  | 
**project_id** | **UUID** |  | [optional] 
**retain_count** | **int** |  | [optional] 
**retain_days** | **int** |  | [optional] 
**schedule** | **str** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.backup_policy import BackupPolicy

# TODO update the JSON string below
json = "{}"
# create an instance of BackupPolicy from a JSON string
backup_policy_instance = BackupPolicy.from_json(json)
# print the JSON string representation of the object
print(BackupPolicy.to_json())

# convert the object into a dict
backup_policy_dict = backup_policy_instance.to_dict()
# create an instance of BackupPolicy from a dict
backup_policy_from_dict = BackupPolicy.from_dict(backup_policy_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


