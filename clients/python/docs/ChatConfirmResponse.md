# ChatConfirmResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cases** | [**List[TestCaseDetail]**](TestCaseDetail.md) |  | 
**created_folder_id** | **UUID** |  | [optional] 
**events** | [**List[ChatCreationEventPublic]**](ChatCreationEventPublic.md) |  | 
**links_created** | **int** |  | 
**requirements** | [**List[Requirement]**](Requirement.md) |  | 

## Example

```python
from vulyk_client.models.chat_confirm_response import ChatConfirmResponse

# TODO update the JSON string below
json = "{}"
# create an instance of ChatConfirmResponse from a JSON string
chat_confirm_response_instance = ChatConfirmResponse.from_json(json)
# print the JSON string representation of the object
print(ChatConfirmResponse.to_json())

# convert the object into a dict
chat_confirm_response_dict = chat_confirm_response_instance.to_dict()
# create an instance of ChatConfirmResponse from a dict
chat_confirm_response_from_dict = ChatConfirmResponse.from_dict(chat_confirm_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


