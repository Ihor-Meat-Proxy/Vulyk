# CaseFieldDiff

Structured field-level comparison for similar-case review.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**changed** | **bool** |  | 
**var_field** | **str** |  | 
**left** | **str** |  | 
**right** | **str** |  | 

## Example

```python
from vulyk_client.models.case_field_diff import CaseFieldDiff

# TODO update the JSON string below
json = "{}"
# create an instance of CaseFieldDiff from a JSON string
case_field_diff_instance = CaseFieldDiff.from_json(json)
# print the JSON string representation of the object
print(CaseFieldDiff.to_json())

# convert the object into a dict
case_field_diff_dict = case_field_diff_instance.to_dict()
# create an instance of CaseFieldDiff from a dict
case_field_diff_from_dict = CaseFieldDiff.from_dict(case_field_diff_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


