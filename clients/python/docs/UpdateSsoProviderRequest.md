# UpdateSsoProviderRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**allowed_email_domains** | **List[str]** |  | [optional] 
**authorization_endpoint** | **str** |  | [optional] 
**client_id** | **str** |  | [optional] 
**client_secret** | **str** | When set, encrypt and store; omit to leave unchanged; empty string clears. | [optional] 
**default_role** | [**ProjectRole**](ProjectRole.md) |  | [optional] 
**display_name** | **str** |  | [optional] 
**enabled** | **bool** |  | [optional] 
**extra_config** | **object** |  | [optional] 
**group_role_mapping** | **object** |  | [optional] 
**issuer_url** | **str** |  | [optional] 
**jwks_uri** | **str** |  | [optional] 
**scopes** | **str** |  | [optional] 
**token_endpoint** | **str** |  | [optional] 
**userinfo_endpoint** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_sso_provider_request import UpdateSsoProviderRequest

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateSsoProviderRequest from a JSON string
update_sso_provider_request_instance = UpdateSsoProviderRequest.from_json(json)
# print the JSON string representation of the object
print(UpdateSsoProviderRequest.to_json())

# convert the object into a dict
update_sso_provider_request_dict = update_sso_provider_request_instance.to_dict()
# create an instance of UpdateSsoProviderRequest from a dict
update_sso_provider_request_from_dict = UpdateSsoProviderRequest.from_dict(update_sso_provider_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


