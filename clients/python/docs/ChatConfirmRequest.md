# ChatConfirmRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config_id** | **UUID** |  | [optional] 
**model** | **str** |  | [optional] 
**proposal** | [**ChatProposal**](ChatProposal.md) | Edited proposal from the preview card. | 
**provider** | **str** | Echo of which model drafted it (for audit). | [optional] 

## Example

```python
from vulyk_client.models.chat_confirm_request import ChatConfirmRequest

# TODO update the JSON string below
json = "{}"
# create an instance of ChatConfirmRequest from a JSON string
chat_confirm_request_instance = ChatConfirmRequest.from_json(json)
# print the JSON string representation of the object
print(ChatConfirmRequest.to_json())

# convert the object into a dict
chat_confirm_request_dict = chat_confirm_request_instance.to_dict()
# create an instance of ChatConfirmRequest from a dict
chat_confirm_request_from_dict = ChatConfirmRequest.from_dict(chat_confirm_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


