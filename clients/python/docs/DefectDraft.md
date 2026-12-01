# DefectDraft


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_key** | **str** |  | [optional] 
**description** | **str** |  | [optional] 
**result_status** | **str** |  | [optional] 
**steps_to_reproduce** | **str** |  | [optional] 
**title** | **str** |  | 

## Example

```python
from vulyk_client.models.defect_draft import DefectDraft

# TODO update the JSON string below
json = "{}"
# create an instance of DefectDraft from a JSON string
defect_draft_instance = DefectDraft.from_json(json)
# print the JSON string representation of the object
print(DefectDraft.to_json())

# convert the object into a dict
defect_draft_dict = defect_draft_instance.to_dict()
# create an instance of DefectDraft from a dict
defect_draft_from_dict = DefectDraft.from_dict(defect_draft_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


