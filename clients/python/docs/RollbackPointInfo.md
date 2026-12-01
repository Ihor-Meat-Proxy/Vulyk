# RollbackPointInfo


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **str** |  | [optional] 
**expires_at** | **str** |  | [optional] 
**from_version** | **str** |  | [optional] 
**id** | **str** |  | 
**size_bytes** | **int** |  | 
**to_version** | **str** |  | [optional] 
**version** | **str** |  | 

## Example

```python
from vulyk_client.models.rollback_point_info import RollbackPointInfo

# TODO update the JSON string below
json = "{}"
# create an instance of RollbackPointInfo from a JSON string
rollback_point_info_instance = RollbackPointInfo.from_json(json)
# print the JSON string representation of the object
print(RollbackPointInfo.to_json())

# convert the object into a dict
rollback_point_info_dict = rollback_point_info_instance.to_dict()
# create an instance of RollbackPointInfo from a dict
rollback_point_info_from_dict = RollbackPointInfo.from_dict(rollback_point_info_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


