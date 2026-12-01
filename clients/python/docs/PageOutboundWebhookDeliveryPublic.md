# PageOutboundWebhookDeliveryPublic


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[PageOutboundWebhookDeliveryPublicItemsInner]**](PageOutboundWebhookDeliveryPublicItemsInner.md) |  | 
**limit** | **int** |  | 
**offset** | **int** |  | 
**total** | **int** |  | 

## Example

```python
from vulyk_client.models.page_outbound_webhook_delivery_public import PageOutboundWebhookDeliveryPublic

# TODO update the JSON string below
json = "{}"
# create an instance of PageOutboundWebhookDeliveryPublic from a JSON string
page_outbound_webhook_delivery_public_instance = PageOutboundWebhookDeliveryPublic.from_json(json)
# print the JSON string representation of the object
print(PageOutboundWebhookDeliveryPublic.to_json())

# convert the object into a dict
page_outbound_webhook_delivery_public_dict = page_outbound_webhook_delivery_public_instance.to_dict()
# create an instance of PageOutboundWebhookDeliveryPublic from a dict
page_outbound_webhook_delivery_public_from_dict = PageOutboundWebhookDeliveryPublic.from_dict(page_outbound_webhook_delivery_public_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


