# BackupFieldMapping


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** |  | 
**archive_key** | **str** |  | 
**archive_name** | **str** |  | 
**target_key** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.backup_field_mapping import BackupFieldMapping

# TODO update the JSON string below
json = "{}"
# create an instance of BackupFieldMapping from a JSON string
backup_field_mapping_instance = BackupFieldMapping.from_json(json)
# print the JSON string representation of the object
print(BackupFieldMapping.to_json())

# convert the object into a dict
backup_field_mapping_dict = backup_field_mapping_instance.to_dict()
# create an instance of BackupFieldMapping from a dict
backup_field_mapping_from_dict = BackupFieldMapping.from_dict(backup_field_mapping_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


