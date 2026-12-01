# UpdateOutboundWebhook


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**enabled** | **bool** |  | [optional] 
**events** | **List[str]** |  | [optional] 
**name** | **str** |  | [optional] 
**rotate_secret** | **bool** |  | [optional] 
**url** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_outbound_webhook import UpdateOutboundWebhook

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateOutboundWebhook from a JSON string
update_outbound_webhook_instance = UpdateOutboundWebhook.from_json(json)
# print the JSON string representation of the object
print(UpdateOutboundWebhook.to_json())

# convert the object into a dict
update_outbound_webhook_dict = update_outbound_webhook_instance.to_dict()
# create an instance of UpdateOutboundWebhook from a dict
update_outbound_webhook_from_dict = UpdateOutboundWebhook.from_dict(update_outbound_webhook_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


