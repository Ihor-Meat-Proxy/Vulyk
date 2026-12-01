# ProposedRequirementDraft


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**acceptance_criteria** | **str** |  | [optional] 
**description** | **str** |  | [optional] 
**title** | **str** |  | 

## Example

```python
from vulyk_client.models.proposed_requirement_draft import ProposedRequirementDraft

# TODO update the JSON string below
json = "{}"
# create an instance of ProposedRequirementDraft from a JSON string
proposed_requirement_draft_instance = ProposedRequirementDraft.from_json(json)
# print the JSON string representation of the object
print(ProposedRequirementDraft.to_json())

# convert the object into a dict
proposed_requirement_draft_dict = proposed_requirement_draft_instance.to_dict()
# create an instance of ProposedRequirementDraft from a dict
proposed_requirement_draft_from_dict = ProposedRequirementDraft.from_dict(proposed_requirement_draft_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


