# ConfigImportRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**bundle** | [**ConfigBundle**](ConfigBundle.md) |  | 
**dry_run** | **bool** |  | [optional] 
**secrets_passphrase** | **str** |  | [optional] 
**strategy** | **str** | merge | replace | [optional] 

## Example

```python
from vulyk_client.models.config_import_request import ConfigImportRequest

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigImportRequest from a JSON string
config_import_request_instance = ConfigImportRequest.from_json(json)
# print the JSON string representation of the object
print(ConfigImportRequest.to_json())

# convert the object into a dict
config_import_request_dict = config_import_request_instance.to_dict()
# create an instance of ConfigImportRequest from a dict
config_import_request_from_dict = ConfigImportRequest.from_dict(config_import_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


