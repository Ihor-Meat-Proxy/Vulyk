# CaseGenerationSource


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**base_ref** | **str** |  | 
**case_id** | **UUID** |  | 
**commit_sha** | **str** |  | [optional] 
**created_at** | **datetime** |  | 
**head_ref** | **str** |  | 
**included_paths** | **List[str]** |  | 
**llm_config_id** | **UUID** | Optional FK to the project/global &#x60;llm_configs&#x60; row used at generation time. | [optional] 
**llm_model** | **str** | Model id that produced the case. | [optional] 
**llm_provider** | **str** | LLM vendor id (&#x60;mock&#x60;, &#x60;openai&#x60;, &#x60;openrouter&#x60;, …). | [optional] 
**meta** | **object** |  | [optional] 
**provider** | **str** | Git host for the diff path (&#x60;github&#x60; / &#x60;gitlab&#x60; / …). Not the LLM vendor. | 
**pull_number** | **int** |  | [optional] 
**pull_url** | **str** |  | [optional] 
**repo_id** | **UUID** |  | [optional] 
**source** | **str** |  | 

## Example

```python
from vulyk_client.models.case_generation_source import CaseGenerationSource

# TODO update the JSON string below
json = "{}"
# create an instance of CaseGenerationSource from a JSON string
case_generation_source_instance = CaseGenerationSource.from_json(json)
# print the JSON string representation of the object
print(CaseGenerationSource.to_json())

# convert the object into a dict
case_generation_source_dict = case_generation_source_instance.to_dict()
# create an instance of CaseGenerationSource from a dict
case_generation_source_from_dict = CaseGenerationSource.from_dict(case_generation_source_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


