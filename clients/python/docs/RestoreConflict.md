# RestoreConflict


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**detail** | **str** |  | 
**entity** | **str** |  | 
**key** | **str** |  | 

## Example

```python
from vulyk_client.models.restore_conflict import RestoreConflict

# TODO update the JSON string below
json = "{}"
# create an instance of RestoreConflict from a JSON string
restore_conflict_instance = RestoreConflict.from_json(json)
# print the JSON string representation of the object
print(RestoreConflict.to_json())

# convert the object into a dict
restore_conflict_dict = restore_conflict_instance.to_dict()
# create an instance of RestoreConflict from a dict
restore_conflict_from_dict = RestoreConflict.from_dict(restore_conflict_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


