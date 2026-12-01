# IntegrationSetting


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config** | **object** |  | 
**created_at** | **datetime** |  | 
**enabled** | **bool** |  | 
**id** | **UUID** |  | 
**kind** | **str** |  | 
**name** | **str** |  | 
**project_id** | **UUID** |  | [optional] 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.integration_setting import IntegrationSetting

# TODO update the JSON string below
json = "{}"
# create an instance of IntegrationSetting from a JSON string
integration_setting_instance = IntegrationSetting.from_json(json)
# print the JSON string representation of the object
print(IntegrationSetting.to_json())

# convert the object into a dict
integration_setting_dict = integration_setting_instance.to_dict()
# create an instance of IntegrationSetting from a dict
integration_setting_from_dict = IntegrationSetting.from_dict(integration_setting_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


