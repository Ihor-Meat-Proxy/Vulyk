# CreatePlan


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_ids** | **List[UUID]** |  | [optional] 
**cases** | [**List[PlanCaseBinding]**](PlanCaseBinding.md) | Optional bindings with dataset overrides. When non-empty, preferred over &#x60;case_ids&#x60;. | [optional] 
**description** | **str** |  | [optional] 
**milestone_id** | **UUID** | Optional milestone / release (#241). | [optional] 
**name** | **str** |  | 

## Example

```python
from vulyk_client.models.create_plan import CreatePlan

# TODO update the JSON string below
json = "{}"
# create an instance of CreatePlan from a JSON string
create_plan_instance = CreatePlan.from_json(json)
# print the JSON string representation of the object
print(CreatePlan.to_json())

# convert the object into a dict
create_plan_dict = create_plan_instance.to_dict()
# create an instance of CreatePlan from a dict
create_plan_from_dict = CreatePlan.from_dict(create_plan_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


