# ConfigExportRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**format** | **str** | json | yaml | [optional] 
**include_data** | **bool** |  | [optional] 
**include_folder_structure** | **bool** |  | [optional] 
**include_memberships** | **bool** |  | [optional] 
**project_ids** | **List[UUID]** |  | [optional] 
**project_keys** | **List[str]** |  | [optional] 
**project_scope** | **str** | all | selected | [optional] 
**secrets_passphrase** | **str** | Optional passphrase to encrypt SSO/integration secrets into the bundle. | [optional] 

## Example

```python
from vulyk_client.models.config_export_request import ConfigExportRequest

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigExportRequest from a JSON string
config_export_request_instance = ConfigExportRequest.from_json(json)
# print the JSON string representation of the object
print(ConfigExportRequest.to_json())

# convert the object into a dict
config_export_request_dict = config_export_request_instance.to_dict()
# create an instance of ConfigExportRequest from a dict
config_export_request_from_dict = ConfigExportRequest.from_dict(config_export_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


