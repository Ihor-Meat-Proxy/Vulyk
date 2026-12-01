# CreateOutboundWebhook


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**enabled** | **bool** |  | [optional] 
**events** | **List[str]** |  | [optional] 
**name** | **str** |  | 
**url** | **str** |  | 

## Example

```python
from vulyk_client.models.create_outbound_webhook import CreateOutboundWebhook

# TODO update the JSON string below
json = "{}"
# create an instance of CreateOutboundWebhook from a JSON string
create_outbound_webhook_instance = CreateOutboundWebhook.from_json(json)
# print the JSON string representation of the object
print(CreateOutboundWebhook.to_json())

# convert the object into a dict
create_outbound_webhook_dict = create_outbound_webhook_instance.to_dict()
# create an instance of CreateOutboundWebhook from a dict
create_outbound_webhook_from_dict = CreateOutboundWebhook.from_dict(create_outbound_webhook_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


