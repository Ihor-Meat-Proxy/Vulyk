# CaseDatasetBinding


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | 
**dataset_id** | **UUID** |  | [optional] 
**dataset_name** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.case_dataset_binding import CaseDatasetBinding

# TODO update the JSON string below
json = "{}"
# create an instance of CaseDatasetBinding from a JSON string
case_dataset_binding_instance = CaseDatasetBinding.from_json(json)
# print the JSON string representation of the object
print(CaseDatasetBinding.to_json())

# convert the object into a dict
case_dataset_binding_dict = case_dataset_binding_instance.to_dict()
# create an instance of CaseDatasetBinding from a dict
case_dataset_binding_from_dict = CaseDatasetBinding.from_dict(case_dataset_binding_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


