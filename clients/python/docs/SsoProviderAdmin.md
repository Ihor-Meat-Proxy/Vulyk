# SsoProviderAdmin


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**allowed_email_domains** | **List[str]** |  | 
**authorization_endpoint** | **str** |  | [optional] 
**client_id** | **str** |  | 
**created_at** | **datetime** |  | 
**default_role** | [**ProjectRole**](ProjectRole.md) |  | 
**display_name** | **str** |  | 
**enabled** | **bool** |  | 
**extra_config** | **object** |  | 
**group_role_mapping** | **object** |  | 
**has_client_secret** | **bool** |  | 
**id** | **UUID** |  | 
**issuer_url** | **str** |  | [optional] 
**jwks_uri** | **str** |  | [optional] 
**provider_key** | **str** |  | 
**scopes** | **str** |  | 
**token_endpoint** | **str** |  | [optional] 
**updated_at** | **datetime** |  | 
**userinfo_endpoint** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.sso_provider_admin import SsoProviderAdmin

# TODO update the JSON string below
json = "{}"
# create an instance of SsoProviderAdmin from a JSON string
sso_provider_admin_instance = SsoProviderAdmin.from_json(json)
# print the JSON string representation of the object
print(SsoProviderAdmin.to_json())

# convert the object into a dict
sso_provider_admin_dict = sso_provider_admin_instance.to_dict()
# create an instance of SsoProviderAdmin from a dict
sso_provider_admin_from_dict = SsoProviderAdmin.from_dict(sso_provider_admin_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


