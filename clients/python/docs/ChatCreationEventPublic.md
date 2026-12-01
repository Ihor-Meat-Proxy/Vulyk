# ChatCreationEventPublic


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **datetime** |  | 
**entity_id** | **UUID** |  | [optional] 
**entity_key** | **str** |  | [optional] 
**id** | **UUID** |  | 
**kind** | **str** |  | 
**model** | **str** |  | 
**project_id** | **UUID** |  | 
**provider** | **str** |  | 
**summary** | **str** |  | 

## Example

```python
from vulyk_client.models.chat_creation_event_public import ChatCreationEventPublic

# TODO update the JSON string below
json = "{}"
# create an instance of ChatCreationEventPublic from a JSON string
chat_creation_event_public_instance = ChatCreationEventPublic.from_json(json)
# print the JSON string representation of the object
print(ChatCreationEventPublic.to_json())

# convert the object into a dict
chat_creation_event_public_dict = chat_creation_event_public_instance.to_dict()
# create an instance of ChatCreationEventPublic from a dict
chat_creation_event_public_from_dict = ChatCreationEventPublic.from_dict(chat_creation_event_public_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


