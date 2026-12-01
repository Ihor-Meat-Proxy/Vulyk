# SsoProviderPublic


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**display_name** | **str** |  | 
**enabled** | **bool** |  | 
**id** | **UUID** |  | 
**provider_key** | **str** |  | 

## Example

```python
from vulyk_client.models.sso_provider_public import SsoProviderPublic

# TODO update the JSON string below
json = "{}"
# create an instance of SsoProviderPublic from a JSON string
sso_provider_public_instance = SsoProviderPublic.from_json(json)
# print the JSON string representation of the object
print(SsoProviderPublic.to_json())

# convert the object into a dict
sso_provider_public_dict = sso_provider_public_instance.to_dict()
# create an instance of SsoProviderPublic from a dict
sso_provider_public_from_dict = SsoProviderPublic.from_dict(sso_provider_public_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


