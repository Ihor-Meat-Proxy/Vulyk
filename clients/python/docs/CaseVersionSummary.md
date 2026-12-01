# CaseVersionSummary


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | 
**change_summary** | **str** |  | 
**created_at** | **datetime** |  | 
**id** | **UUID** |  | 
**version** | **int** |  | 

## Example

```python
from vulyk_client.models.case_version_summary import CaseVersionSummary

# TODO update the JSON string below
json = "{}"
# create an instance of CaseVersionSummary from a JSON string
case_version_summary_instance = CaseVersionSummary.from_json(json)
# print the JSON string representation of the object
print(CaseVersionSummary.to_json())

# convert the object into a dict
case_version_summary_dict = case_version_summary_instance.to_dict()
# create an instance of CaseVersionSummary from a dict
case_version_summary_from_dict = CaseVersionSummary.from_dict(case_version_summary_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


