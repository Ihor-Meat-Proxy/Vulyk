# PageOutboundWebhookDeliveryPublicItemsInner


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
from vulyk_client.models.page_outbound_webhook_delivery_public_items_inner import PageOutboundWebhookDeliveryPublicItemsInner

# TODO update the JSON string below
json = "{}"
# create an instance of PageOutboundWebhookDeliveryPublicItemsInner from a JSON string
page_outbound_webhook_delivery_public_items_inner_instance = PageOutboundWebhookDeliveryPublicItemsInner.from_json(json)
# print the JSON string representation of the object
print(PageOutboundWebhookDeliveryPublicItemsInner.to_json())

# convert the object into a dict
page_outbound_webhook_delivery_public_items_inner_dict = page_outbound_webhook_delivery_public_items_inner_instance.to_dict()
# create an instance of PageOutboundWebhookDeliveryPublicItemsInner from a dict
page_outbound_webhook_delivery_public_items_inner_from_dict = PageOutboundWebhookDeliveryPublicItemsInner.from_dict(page_outbound_webhook_delivery_public_items_inner_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


