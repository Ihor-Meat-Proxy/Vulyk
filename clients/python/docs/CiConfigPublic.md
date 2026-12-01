# CiConfigPublic

API-safe CI config: provider tokens and webhook secrets are redacted.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config** | **object** |  | 
**created_at** | **datetime** |  | 
**enabled** | **bool** |  | 
**has_token** | **bool** |  | 
**has_webhook_secret** | **bool** |  | 
**id** | **UUID** |  | 
**name** | **str** |  | 
**project_id** | **UUID** |  | 
**provider** | **str** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.ci_config_public import CiConfigPublic

# TODO update the JSON string below
json = "{}"
# create an instance of CiConfigPublic from a JSON string
ci_config_public_instance = CiConfigPublic.from_json(json)
# print the JSON string representation of the object
print(CiConfigPublic.to_json())

# convert the object into a dict
ci_config_public_dict = ci_config_public_instance.to_dict()
# create an instance of CiConfigPublic from a dict
ci_config_public_from_dict = CiConfigPublic.from_dict(ci_config_public_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


