# IntegrationPublic


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**base_url** | **str** |  | 
**config** | **object** |  | 
**created_at** | **datetime** |  | 
**enabled** | **bool** |  | 
**has_secrets** | **bool** |  | 
**id** | **UUID** |  | 
**kind** | **str** |  | 
**name** | **str** |  | 
**project_id** | **UUID** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.integration_public import IntegrationPublic

# TODO update the JSON string below
json = "{}"
# create an instance of IntegrationPublic from a JSON string
integration_public_instance = IntegrationPublic.from_json(json)
# print the JSON string representation of the object
print(IntegrationPublic.to_json())

# convert the object into a dict
integration_public_dict = integration_public_instance.to_dict()
# create an instance of IntegrationPublic from a dict
integration_public_from_dict = IntegrationPublic.from_dict(integration_public_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


