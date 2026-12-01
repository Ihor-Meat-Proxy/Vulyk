# BackupTestResult


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**message** | **str** |  | 
**ok** | **bool** |  | 

## Example

```python
from vulyk_client.models.backup_test_result import BackupTestResult

# TODO update the JSON string below
json = "{}"
# create an instance of BackupTestResult from a JSON string
backup_test_result_instance = BackupTestResult.from_json(json)
# print the JSON string representation of the object
print(BackupTestResult.to_json())

# convert the object into a dict
backup_test_result_dict = backup_test_result_instance.to_dict()
# create an instance of BackupTestResult from a dict
backup_test_result_from_dict = BackupTestResult.from_dict(backup_test_result_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


