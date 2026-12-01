# CaseRequirementLink


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | 
**created_at** | **datetime** |  | 
**requirement_id** | **UUID** |  | 

## Example

```python
from vulyk_client.models.case_requirement_link import CaseRequirementLink

# TODO update the JSON string below
json = "{}"
# create an instance of CaseRequirementLink from a JSON string
case_requirement_link_instance = CaseRequirementLink.from_json(json)
# print the JSON string representation of the object
print(CaseRequirementLink.to_json())

# convert the object into a dict
case_requirement_link_dict = case_requirement_link_instance.to_dict()
# create an instance of CaseRequirementLink from a dict
case_requirement_link_from_dict = CaseRequirementLink.from_dict(case_requirement_link_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


