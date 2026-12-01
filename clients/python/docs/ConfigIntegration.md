# ConfigIntegration


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config** | **object** |  | 
**enabled** | **bool** |  | 
**kind** | **str** |  | 
**name** | **str** |  | 
**project_key** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.config_integration import ConfigIntegration

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigIntegration from a JSON string
config_integration_instance = ConfigIntegration.from_json(json)
# print the JSON string representation of the object
print(ConfigIntegration.to_json())

# convert the object into a dict
config_integration_dict = config_integration_instance.to_dict()
# create an instance of ConfigIntegration from a dict
config_integration_from_dict = ConfigIntegration.from_dict(config_integration_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


