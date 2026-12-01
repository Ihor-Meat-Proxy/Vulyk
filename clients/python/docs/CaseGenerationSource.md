# CaseGenerationSource


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**base_ref** | **str** |  | 
**case_id** | **UUID** |  | 
**commit_sha** | **str** |  | [optional] 
**head_ref** | **str** |  | 
**included_paths** | **List[str]** |  | 
**meta** | **object** |  | [optional] 
**provider** | **str** |  | 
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


