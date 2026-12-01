# AutoCreatedCaseSummary

Summary of a draft case auto-created (or that would be created under dry-run) for an unmatched CI result.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**automation_id** | **str** |  | [optional] 
**case_id** | **UUID** | Set when the case was actually persisted; &#x60;null&#x60; under dry-run. | [optional] 
**key** | **str** | Allocated Vulyk key when persisted; &#x60;null&#x60; under dry-run. | [optional] 
**matched_by** | **str** | Lookup token that failed to match (case key / automation_id). | 
**title** | **str** |  | 

## Example

```python
from vulyk_client.models.auto_created_case_summary import AutoCreatedCaseSummary

# TODO update the JSON string below
json = "{}"
# create an instance of AutoCreatedCaseSummary from a JSON string
auto_created_case_summary_instance = AutoCreatedCaseSummary.from_json(json)
# print the JSON string representation of the object
print(AutoCreatedCaseSummary.to_json())

# convert the object into a dict
auto_created_case_summary_dict = auto_created_case_summary_instance.to_dict()
# create an instance of AutoCreatedCaseSummary from a dict
auto_created_case_summary_from_dict = AutoCreatedCaseSummary.from_dict(auto_created_case_summary_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


