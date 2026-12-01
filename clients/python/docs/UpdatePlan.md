# UpdatePlan


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_ids** | **List[UUID]** |  | [optional] 
**cases** | [**List[PlanCaseBinding]**](PlanCaseBinding.md) | When set, replaces plan cases (including dataset overrides). Preferred over &#x60;case_ids&#x60;. | [optional] 
**description** | **str** |  | [optional] 
**milestone_id** | **UUID** | Set to link; &#x60;null&#x60; clears. Omit to leave unchanged (#241). | [optional] 
**name** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_plan import UpdatePlan

# TODO update the JSON string below
json = "{}"
# create an instance of UpdatePlan from a JSON string
update_plan_instance = UpdatePlan.from_json(json)
# print the JSON string representation of the object
print(UpdatePlan.to_json())

# convert the object into a dict
update_plan_dict = update_plan_instance.to_dict()
# create an instance of UpdatePlan from a dict
update_plan_from_dict = UpdatePlan.from_dict(update_plan_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


