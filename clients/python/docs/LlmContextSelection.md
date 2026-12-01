# LlmContextSelection


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_ids** | **List[UUID]** | Existing cases to include as examples / coverage context. | [optional] 
**document_ids** | **List[UUID]** | Uploaded project documents (text/markdown MVP). | [optional] 
**exclude_paths** | **List[str]** | Path exclude filters (exact path or prefix ending with &#x60;/&#x60;). | [optional] 
**file_paths** | **List[str]** | Restrict repo files to these exact paths (when non-empty, include/exclude ignored). | [optional] 
**include_paths** | **List[str]** | Path include filters (exact path or prefix ending with &#x60;/&#x60;). | [optional] 
**repo_id** | **UUID** | Linked automation repo whose indexed files may be included. | [optional] 
**repo_query** | **str** | Optional BM25 query when selecting repo files without explicit paths. | [optional] 
**requirement_ids** | **List[UUID]** |  | [optional] 
**requirements_text** | **str** | Free-text requirements (merged with resolved requirement_ids). | [optional] 
**token_budget** | **int** | Soft token budget for assembly / preview (default 8000). | [optional] 

## Example

```python
from vulyk_client.models.llm_context_selection import LlmContextSelection

# TODO update the JSON string below
json = "{}"
# create an instance of LlmContextSelection from a JSON string
llm_context_selection_instance = LlmContextSelection.from_json(json)
# print the JSON string representation of the object
print(LlmContextSelection.to_json())

# convert the object into a dict
llm_context_selection_dict = llm_context_selection_instance.to_dict()
# create an instance of LlmContextSelection from a dict
llm_context_selection_from_dict = LlmContextSelection.from_dict(llm_context_selection_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


