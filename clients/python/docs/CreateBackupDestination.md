# CreateBackupDestination


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config** | **object** |  | [optional] 
**enabled** | **bool** |  | [optional] 
**kind** | **str** |  | 
**name** | **str** |  | 
**secrets** | **object** | Plaintext secrets object (token, app_password, service_account_json, …). Encrypted at rest. | [optional] 

## Example

```python
from vulyk_client.models.create_backup_destination import CreateBackupDestination

# TODO update the JSON string below
json = "{}"
# create an instance of CreateBackupDestination from a JSON string
create_backup_destination_instance = CreateBackupDestination.from_json(json)
# print the JSON string representation of the object
print(CreateBackupDestination.to_json())

# convert the object into a dict
create_backup_destination_dict = create_backup_destination_instance.to_dict()
# create an instance of CreateBackupDestination from a dict
create_backup_destination_from_dict = CreateBackupDestination.from_dict(create_backup_destination_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


