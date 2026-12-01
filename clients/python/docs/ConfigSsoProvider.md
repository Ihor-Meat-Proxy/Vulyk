# ConfigSsoProvider


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config** | **object** |  | 
**enabled** | **bool** |  | 
**encrypted_secrets** | **str** | Secrets are omitted unless encrypted_secrets is set. | [optional] 
**key** | **str** |  | 
**name** | **str** |  | 
**provider_type** | **str** |  | 

## Example

```python
from vulyk_client.models.config_sso_provider import ConfigSsoProvider

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigSsoProvider from a JSON string
config_sso_provider_instance = ConfigSsoProvider.from_json(json)
# print the JSON string representation of the object
print(ConfigSsoProvider.to_json())

# convert the object into a dict
config_sso_provider_dict = config_sso_provider_instance.to_dict()
# create an instance of ConfigSsoProvider from a dict
config_sso_provider_from_dict = ConfigSsoProvider.from_dict(config_sso_provider_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


