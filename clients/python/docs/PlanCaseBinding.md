# PlanCaseBinding

Plan case entry with optional dataset override (#237).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | 
**dataset_id** | **UUID** |  | [optional] 

## Example

```python
from vulyk_client.models.plan_case_binding import PlanCaseBinding

# TODO update the JSON string below
json = "{}"
# create an instance of PlanCaseBinding from a JSON string
plan_case_binding_instance = PlanCaseBinding.from_json(json)
# print the JSON string representation of the object
print(PlanCaseBinding.to_json())

# convert the object into a dict
plan_case_binding_dict = plan_case_binding_instance.to_dict()
# create an instance of PlanCaseBinding from a dict
plan_case_binding_from_dict = PlanCaseBinding.from_dict(plan_case_binding_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


