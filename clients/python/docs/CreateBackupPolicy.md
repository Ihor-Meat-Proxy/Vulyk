# CreateBackupPolicy


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**debounce_minutes** | **int** |  | [optional] 
**destination_id** | **UUID** |  | 
**enabled** | **bool** |  | [optional] 
**include_attachments** | **bool** |  | [optional] 
**pack_mode** | **str** |  | [optional] 
**project_id** | **UUID** |  | [optional] 
**retain_count** | **int** |  | [optional] 
**retain_days** | **int** |  | [optional] 
**schedule** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.create_backup_policy import CreateBackupPolicy

# TODO update the JSON string below
json = "{}"
# create an instance of CreateBackupPolicy from a JSON string
create_backup_policy_instance = CreateBackupPolicy.from_json(json)
# print the JSON string representation of the object
print(CreateBackupPolicy.to_json())

# convert the object into a dict
create_backup_policy_dict = create_backup_policy_instance.to_dict()
# create an instance of CreateBackupPolicy from a dict
create_backup_policy_from_dict = CreateBackupPolicy.from_dict(create_backup_policy_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


