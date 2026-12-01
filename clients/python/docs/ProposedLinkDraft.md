# ProposedLinkDraft


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_index** | **int** | Index into the proposed cases list. | 
**requirement_index** | **int** | Index into the proposed requirements list (same proposal or 0 if only cases). | [optional] 

## Example

```python
from vulyk_client.models.proposed_link_draft import ProposedLinkDraft

# TODO update the JSON string below
json = "{}"
# create an instance of ProposedLinkDraft from a JSON string
proposed_link_draft_instance = ProposedLinkDraft.from_json(json)
# print the JSON string representation of the object
print(ProposedLinkDraft.to_json())

# convert the object into a dict
proposed_link_draft_dict = proposed_link_draft_instance.to_dict()
# create an instance of ProposedLinkDraft from a dict
proposed_link_draft_from_dict = ProposedLinkDraft.from_dict(proposed_link_draft_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


