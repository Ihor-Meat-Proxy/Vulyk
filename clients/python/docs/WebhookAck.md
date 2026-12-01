# WebhookAck


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**dispatch_id** | **UUID** |  | [optional] 
**received** | **bool** |  | 
**status** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.webhook_ack import WebhookAck

# TODO update the JSON string below
json = "{}"
# create an instance of WebhookAck from a JSON string
webhook_ack_instance = WebhookAck.from_json(json)
# print the JSON string representation of the object
print(WebhookAck.to_json())

# convert the object into a dict
webhook_ack_dict = webhook_ack_instance.to_dict()
# create an instance of WebhookAck from a dict
webhook_ack_from_dict = WebhookAck.from_dict(webhook_ack_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


