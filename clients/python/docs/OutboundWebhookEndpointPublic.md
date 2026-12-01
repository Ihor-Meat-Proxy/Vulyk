# OutboundWebhookEndpointPublic


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **datetime** |  | 
**enabled** | **bool** |  | 
**events** | **List[str]** |  | 
**has_secret** | **bool** |  | 
**id** | **UUID** |  | 
**name** | **str** |  | 
**project_id** | **UUID** |  | 
**updated_at** | **datetime** |  | 
**url** | **str** |  | 

## Example

```python
from vulyk_client.models.outbound_webhook_endpoint_public import OutboundWebhookEndpointPublic

# TODO update the JSON string below
json = "{}"
# create an instance of OutboundWebhookEndpointPublic from a JSON string
outbound_webhook_endpoint_public_instance = OutboundWebhookEndpointPublic.from_json(json)
# print the JSON string representation of the object
print(OutboundWebhookEndpointPublic.to_json())

# convert the object into a dict
outbound_webhook_endpoint_public_dict = outbound_webhook_endpoint_public_instance.to_dict()
# create an instance of OutboundWebhookEndpointPublic from a dict
outbound_webhook_endpoint_public_from_dict = OutboundWebhookEndpointPublic.from_dict(outbound_webhook_endpoint_public_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


