# UpdateBackupDestination


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config** | **object** |  | [optional] 
**enabled** | **bool** |  | [optional] 
**name** | **str** |  | [optional] 
**secrets** | **object** | When set, replaces stored secrets. Omit to keep existing. Empty object clears. | [optional] 

## Example

```python
from vulyk_client.models.update_backup_destination import UpdateBackupDestination

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateBackupDestination from a JSON string
update_backup_destination_instance = UpdateBackupDestination.from_json(json)
# print the JSON string representation of the object
print(UpdateBackupDestination.to_json())

# convert the object into a dict
update_backup_destination_dict = update_backup_destination_instance.to_dict()
# create an instance of UpdateBackupDestination from a dict
update_backup_destination_from_dict = UpdateBackupDestination.from_dict(update_backup_destination_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


