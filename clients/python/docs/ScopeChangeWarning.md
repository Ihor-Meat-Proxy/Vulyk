# ScopeChangeWarning


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**hidden_project_ids** | **List[UUID]** |  | 
**values_retained** | **bool** |  | 
**warning** | **str** |  | 

## Example

```python
from vulyk_client.models.scope_change_warning import ScopeChangeWarning

# TODO update the JSON string below
json = "{}"
# create an instance of ScopeChangeWarning from a JSON string
scope_change_warning_instance = ScopeChangeWarning.from_json(json)
# print the JSON string representation of the object
print(ScopeChangeWarning.to_json())

# convert the object into a dict
scope_change_warning_dict = scope_change_warning_instance.to_dict()
# create an instance of ScopeChangeWarning from a dict
scope_change_warning_from_dict = ScopeChangeWarning.from_dict(scope_change_warning_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


