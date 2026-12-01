# GeneratedCaseDraft


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **str** |  | 
**key** | **str** |  | 
**precondition** | **str** |  | 
**priority** | **str** |  | 
**steps** | [**List[CreateStep]**](CreateStep.md) |  | 
**title** | **str** |  | 

## Example

```python
from vulyk_client.models.generated_case_draft import GeneratedCaseDraft

# TODO update the JSON string below
json = "{}"
# create an instance of GeneratedCaseDraft from a JSON string
generated_case_draft_instance = GeneratedCaseDraft.from_json(json)
# print the JSON string representation of the object
print(GeneratedCaseDraft.to_json())

# convert the object into a dict
generated_case_draft_dict = generated_case_draft_instance.to_dict()
# create an instance of GeneratedCaseDraft from a dict
generated_case_draft_from_dict = GeneratedCaseDraft.from_dict(generated_case_draft_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


