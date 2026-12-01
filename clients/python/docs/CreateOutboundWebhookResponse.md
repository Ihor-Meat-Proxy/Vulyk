# CreateOutboundWebhookResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**endpoint** | [**OutboundWebhookEndpointPublic**](OutboundWebhookEndpointPublic.md) |  | 
**secret** | **str** | Plaintext signing secret — shown once on create or secret rotation. | 

## Example

```python
from vulyk_client.models.create_outbound_webhook_response import CreateOutboundWebhookResponse

# TODO update the JSON string below
json = "{}"
# create an instance of CreateOutboundWebhookResponse from a JSON string
create_outbound_webhook_response_instance = CreateOutboundWebhookResponse.from_json(json)
# print the JSON string representation of the object
print(CreateOutboundWebhookResponse.to_json())

# convert the object into a dict
create_outbound_webhook_response_dict = create_outbound_webhook_response_instance.to_dict()
# create an instance of CreateOutboundWebhookResponse from a dict
create_outbound_webhook_response_from_dict = CreateOutboundWebhookResponse.from_dict(create_outbound_webhook_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


