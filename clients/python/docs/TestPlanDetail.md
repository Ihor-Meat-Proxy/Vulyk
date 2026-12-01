# TestPlanDetail


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_count** | **int** |  | 
**case_ids** | **List[UUID]** |  | 
**cases** | [**List[PlanCaseBinding]**](PlanCaseBinding.md) | Case bindings including optional plan-level dataset overrides (#237). | [optional] 
**plan** | [**TestPlan**](TestPlan.md) |  | 

## Example

```python
from vulyk_client.models.test_plan_detail import TestPlanDetail

# TODO update the JSON string below
json = "{}"
# create an instance of TestPlanDetail from a JSON string
test_plan_detail_instance = TestPlanDetail.from_json(json)
# print the JSON string representation of the object
print(TestPlanDetail.to_json())

# convert the object into a dict
test_plan_detail_dict = test_plan_detail_instance.to_dict()
# create an instance of TestPlanDetail from a dict
test_plan_detail_from_dict = TestPlanDetail.from_dict(test_plan_detail_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


