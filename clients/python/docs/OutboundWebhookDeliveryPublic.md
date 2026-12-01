# OutboundWebhookDeliveryPublic


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**attempt_count** | **int** |  | 
**created_at** | **datetime** |  | 
**delivered_at** | **datetime** |  | [optional] 
**endpoint_id** | **UUID** |  | 
**event_type** | **str** |  | 
**http_status** | **int** |  | [optional] 
**id** | **UUID** |  | 
**job_id** | **UUID** |  | [optional] 
**last_error** | **str** |  | [optional] 
**payload** | **object** |  | 
**project_id** | **UUID** |  | 
**response_body** | **str** |  | [optional] 
**status** | **str** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.outbound_webhook_delivery_public import OutboundWebhookDeliveryPublic

# TODO update the JSON string below
json = "{}"
# create an instance of OutboundWebhookDeliveryPublic from a JSON string
outbound_webhook_delivery_public_instance = OutboundWebhookDeliveryPublic.from_json(json)
# print the JSON string representation of the object
print(OutboundWebhookDeliveryPublic.to_json())

# convert the object into a dict
outbound_webhook_delivery_public_dict = outbound_webhook_delivery_public_instance.to_dict()
# create an instance of OutboundWebhookDeliveryPublic from a dict
outbound_webhook_delivery_public_from_dict = OutboundWebhookDeliveryPublic.from_dict(outbound_webhook_delivery_public_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


