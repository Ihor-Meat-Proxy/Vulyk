# UpsertIntegrationSetting


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config** | **object** |  | [optional] 
**enabled** | **bool** |  | [optional] 
**kind** | **str** |  | 
**name** | **str** |  | 
**project_id** | **UUID** |  | [optional] 

## Example

```python
from vulyk_client.models.upsert_integration_setting import UpsertIntegrationSetting

# TODO update the JSON string below
json = "{}"
# create an instance of UpsertIntegrationSetting from a JSON string
upsert_integration_setting_instance = UpsertIntegrationSetting.from_json(json)
# print the JSON string representation of the object
print(UpsertIntegrationSetting.to_json())

# convert the object into a dict
upsert_integration_setting_dict = upsert_integration_setting_instance.to_dict()
# create an instance of UpsertIntegrationSetting from a dict
upsert_integration_setting_from_dict = UpsertIntegrationSetting.from_dict(upsert_integration_setting_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


