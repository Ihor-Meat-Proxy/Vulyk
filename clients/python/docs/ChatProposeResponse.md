# ChatProposeResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**answer** | **str** |  | [optional] 
**clarify_question** | **str** |  | [optional] 
**confirmation_prompt** | **str** | Human-readable confirmation prompt for the UI. | [optional] 
**kind** | [**ChatResponseKind**](ChatResponseKind.md) |  | 
**model** | **str** |  | 
**proposal** | [**ChatProposal**](ChatProposal.md) |  | [optional] 
**provider** | **str** |  | 

## Example

```python
from vulyk_client.models.chat_propose_response import ChatProposeResponse

# TODO update the JSON string below
json = "{}"
# create an instance of ChatProposeResponse from a JSON string
chat_propose_response_instance = ChatProposeResponse.from_json(json)
# print the JSON string representation of the object
print(ChatProposeResponse.to_json())

# convert the object into a dict
chat_propose_response_dict = chat_propose_response_instance.to_dict()
# create an instance of ChatProposeResponse from a dict
chat_propose_response_from_dict = ChatProposeResponse.from_dict(chat_propose_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


