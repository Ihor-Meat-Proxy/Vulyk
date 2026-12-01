# SharedStepDetail


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **datetime** |  | 
**description** | **str** |  | 
**id** | **UUID** |  | 
**name** | **str** |  | 
**project_id** | **UUID** |  | 
**updated_at** | **datetime** |  | 
**lines** | [**List[SharedStepLine]**](SharedStepLine.md) |  | 
**usage_count** | **int** |  | 

## Example

```python
from vulyk_client.models.shared_step_detail import SharedStepDetail

# TODO update the JSON string below
json = "{}"
# create an instance of SharedStepDetail from a JSON string
shared_step_detail_instance = SharedStepDetail.from_json(json)
# print the JSON string representation of the object
print(SharedStepDetail.to_json())

# convert the object into a dict
shared_step_detail_dict = shared_step_detail_instance.to_dict()
# create an instance of SharedStepDetail from a dict
shared_step_detail_from_dict = SharedStepDetail.from_dict(shared_step_detail_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


