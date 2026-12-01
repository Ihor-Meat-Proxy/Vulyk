# ImportCaseDraft


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**automation_id** | **str** |  | [optional] 
**custom_fields** | **Dict[str, Optional[object]]** | Custom field values keyed by field definition key. | [optional] 
**description** | **str** |  | [optional] 
**external_id** | **str** |  | [optional] 
**key** | **str** |  | [optional] 
**precondition** | **str** |  | [optional] 
**priority** | **str** |  | [optional] 
**source_fields** | **object** |  | [optional] 
**status** | **str** |  | [optional] 
**steps** | [**List[ImportStepDraft]**](ImportStepDraft.md) |  | [optional] 
**suite_name** | **str** |  | [optional] 
**title** | **str** |  | 

## Example

```python
from vulyk_client.models.import_case_draft import ImportCaseDraft

# TODO update the JSON string below
json = "{}"
# create an instance of ImportCaseDraft from a JSON string
import_case_draft_instance = ImportCaseDraft.from_json(json)
# print the JSON string representation of the object
print(ImportCaseDraft.to_json())

# convert the object into a dict
import_case_draft_dict = import_case_draft_instance.to_dict()
# create an instance of ImportCaseDraft from a dict
import_case_draft_from_dict = ImportCaseDraft.from_dict(import_case_draft_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


