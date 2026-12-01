# RemoteRequirement


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **str** |  | [optional] 
**external_id** | **str** |  | 
**external_key** | **str** |  | 
**raw** | **object** |  | [optional] 
**title** | **str** |  | 
**url** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.remote_requirement import RemoteRequirement

# TODO update the JSON string below
json = "{}"
# create an instance of RemoteRequirement from a JSON string
remote_requirement_instance = RemoteRequirement.from_json(json)
# print the JSON string representation of the object
print(RemoteRequirement.to_json())

# convert the object into a dict
remote_requirement_dict = remote_requirement_instance.to_dict()
# create an instance of RemoteRequirement from a dict
remote_requirement_from_dict = RemoteRequirement.from_dict(remote_requirement_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


