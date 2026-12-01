# CiDispatch


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ci_config_id** | **UUID** |  | 
**created_at** | **datetime** |  | 
**external_id** | **str** |  | [optional] 
**external_url** | **str** |  | [optional] 
**id** | **UUID** |  | 
**inputs** | **object** |  | 
**last_error** | **str** |  | [optional] 
**project_id** | **UUID** |  | 
**run_id** | **UUID** |  | [optional] 
**status** | **str** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.ci_dispatch import CiDispatch

# TODO update the JSON string below
json = "{}"
# create an instance of CiDispatch from a JSON string
ci_dispatch_instance = CiDispatch.from_json(json)
# print the JSON string representation of the object
print(CiDispatch.to_json())

# convert the object into a dict
ci_dispatch_dict = ci_dispatch_instance.to_dict()
# create an instance of CiDispatch from a dict
ci_dispatch_from_dict = CiDispatch.from_dict(ci_dispatch_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


