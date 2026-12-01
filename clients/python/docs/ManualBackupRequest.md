# ManualBackupRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**destination_id** | **UUID** |  | 
**include_attachments** | **bool** |  | [optional] 
**pack_mode** | **str** |  | [optional] 
**project_id** | **UUID** |  | [optional] 

## Example

```python
from vulyk_client.models.manual_backup_request import ManualBackupRequest

# TODO update the JSON string below
json = "{}"
# create an instance of ManualBackupRequest from a JSON string
manual_backup_request_instance = ManualBackupRequest.from_json(json)
# print the JSON string representation of the object
print(ManualBackupRequest.to_json())

# convert the object into a dict
manual_backup_request_dict = manual_backup_request_instance.to_dict()
# create an instance of ManualBackupRequest from a dict
manual_backup_request_from_dict = ManualBackupRequest.from_dict(manual_backup_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


