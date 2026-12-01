# ChatProposeRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config_id** | **UUID** |  | [optional] 
**history** | [**List[ChatMessage]**](ChatMessage.md) |  | [optional] 
**message** | **str** |  | 

## Example

```python
from vulyk_client.models.chat_propose_request import ChatProposeRequest

# TODO update the JSON string below
json = "{}"
# create an instance of ChatProposeRequest from a JSON string
chat_propose_request_instance = ChatProposeRequest.from_json(json)
# print the JSON string representation of the object
print(ChatProposeRequest.to_json())

# convert the object into a dict
chat_propose_request_dict = chat_propose_request_instance.to_dict()
# create an instance of ChatProposeRequest from a dict
chat_propose_request_from_dict = ChatProposeRequest.from_dict(chat_propose_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


