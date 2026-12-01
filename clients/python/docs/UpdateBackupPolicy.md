# UpdateBackupPolicy


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**clear_project** | **bool** | When true, clears project_id (all projects). | [optional] 
**debounce_minutes** | **int** |  | [optional] 
**destination_id** | **UUID** |  | [optional] 
**enabled** | **bool** |  | [optional] 
**include_attachments** | **bool** |  | [optional] 
**pack_mode** | **str** |  | [optional] 
**project_id** | **UUID** |  | [optional] 
**retain_count** | **int** |  | [optional] 
**retain_days** | **int** |  | [optional] 
**schedule** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_backup_policy import UpdateBackupPolicy

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateBackupPolicy from a JSON string
update_backup_policy_instance = UpdateBackupPolicy.from_json(json)
# print the JSON string representation of the object
print(UpdateBackupPolicy.to_json())

# convert the object into a dict
update_backup_policy_dict = update_backup_policy_instance.to_dict()
# create an instance of UpdateBackupPolicy from a dict
update_backup_policy_from_dict = UpdateBackupPolicy.from_dict(update_backup_policy_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


