# ImportStepDraft


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** |  | 
**data** | **str** |  | [optional] 
**expected_result** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.import_step_draft import ImportStepDraft

# TODO update the JSON string below
json = "{}"
# create an instance of ImportStepDraft from a JSON string
import_step_draft_instance = ImportStepDraft.from_json(json)
# print the JSON string representation of the object
print(ImportStepDraft.to_json())

# convert the object into a dict
import_step_draft_dict = import_step_draft_instance.to_dict()
# create an instance of ImportStepDraft from a dict
import_step_draft_from_dict = ImportStepDraft.from_dict(import_step_draft_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


