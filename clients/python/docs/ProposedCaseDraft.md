# ProposedCaseDraft


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **str** |  | [optional] 
**precondition** | **str** |  | [optional] 
**priority** | **str** |  | [optional] 
**steps** | [**List[CreateStep]**](CreateStep.md) |  | [optional] 
**tags** | **List[str]** |  | [optional] 
**title** | **str** |  | 

## Example

```python
from vulyk_client.models.proposed_case_draft import ProposedCaseDraft

# TODO update the JSON string below
json = "{}"
# create an instance of ProposedCaseDraft from a JSON string
proposed_case_draft_instance = ProposedCaseDraft.from_json(json)
# print the JSON string representation of the object
print(ProposedCaseDraft.to_json())

# convert the object into a dict
proposed_case_draft_dict = proposed_case_draft_instance.to_dict()
# create an instance of ProposedCaseDraft from a dict
proposed_case_draft_from_dict = ProposedCaseDraft.from_dict(proposed_case_draft_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


