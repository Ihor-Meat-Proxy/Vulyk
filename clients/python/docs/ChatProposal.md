# ChatProposal


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cases** | [**List[ProposedCaseDraft]**](ProposedCaseDraft.md) |  | [optional] 
**links** | [**List[ProposedLinkDraft]**](ProposedLinkDraft.md) |  | [optional] 
**placement** | [**ChatPlacement**](ChatPlacement.md) |  | 
**requirements** | [**List[ProposedRequirementDraft]**](ProposedRequirementDraft.md) |  | [optional] 

## Example

```python
from vulyk_client.models.chat_proposal import ChatProposal

# TODO update the JSON string below
json = "{}"
# create an instance of ChatProposal from a JSON string
chat_proposal_instance = ChatProposal.from_json(json)
# print the JSON string representation of the object
print(ChatProposal.to_json())

# convert the object into a dict
chat_proposal_dict = chat_proposal_instance.to_dict()
# create an instance of ChatProposal from a dict
chat_proposal_from_dict = ChatProposal.from_dict(chat_proposal_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


