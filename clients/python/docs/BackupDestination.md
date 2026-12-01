# BackupDestination


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config** | **object** |  | 
**created_at** | **datetime** |  | 
**enabled** | **bool** |  | 
**has_secrets** | **bool** | True when encrypted secrets are stored (never expose ciphertext). | [optional] 
**id** | **UUID** |  | 
**kind** | **str** |  | 
**name** | **str** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.backup_destination import BackupDestination

# TODO update the JSON string below
json = "{}"
# create an instance of BackupDestination from a JSON string
backup_destination_instance = BackupDestination.from_json(json)
# print the JSON string representation of the object
print(BackupDestination.to_json())

# convert the object into a dict
backup_destination_dict = backup_destination_instance.to_dict()
# create an instance of BackupDestination from a dict
backup_destination_from_dict = BackupDestination.from_dict(backup_destination_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


