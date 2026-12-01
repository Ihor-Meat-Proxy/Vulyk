# CoverageLinkedCase


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | 
**case_key** | **str** |  | 
**latest_status** | **str** |  | [optional] 
**title** | **str** |  | 

## Example

```python
from vulyk_client.models.coverage_linked_case import CoverageLinkedCase

# TODO update the JSON string below
json = "{}"
# create an instance of CoverageLinkedCase from a JSON string
coverage_linked_case_instance = CoverageLinkedCase.from_json(json)
# print the JSON string representation of the object
print(CoverageLinkedCase.to_json())

# convert the object into a dict
coverage_linked_case_dict = coverage_linked_case_instance.to_dict()
# create an instance of CoverageLinkedCase from a dict
coverage_linked_case_from_dict = CoverageLinkedCase.from_dict(coverage_linked_case_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


