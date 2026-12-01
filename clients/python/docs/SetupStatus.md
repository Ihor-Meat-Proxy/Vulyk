# SetupStatus


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**setup_completed** | **bool** |  | 
**setup_required** | **bool** |  | 

## Example

```python
from vulyk_client.models.setup_status import SetupStatus

# TODO update the JSON string below
json = "{}"
# create an instance of SetupStatus from a JSON string
setup_status_instance = SetupStatus.from_json(json)
# print the JSON string representation of the object
print(SetupStatus.to_json())

# convert the object into a dict
setup_status_dict = setup_status_instance.to_dict()
# create an instance of SetupStatus from a dict
setup_status_from_dict = SetupStatus.from_dict(setup_status_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


