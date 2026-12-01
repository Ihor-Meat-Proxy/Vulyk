# UpdateRequirement


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**acceptance_criteria** | **str** |  | [optional] 
**clear_folder** | **bool** | Set true to move to root (clear folder). | [optional] 
**description** | **str** |  | [optional] 
**external_id** | **str** |  | [optional] 
**external_key** | **str** |  | [optional] 
**folder_id** | **UUID** |  | [optional] 
**metadata** | **object** |  | [optional] 
**title** | **str** |  | [optional] 
**url** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_requirement import UpdateRequirement

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateRequirement from a JSON string
update_requirement_instance = UpdateRequirement.from_json(json)
# print the JSON string representation of the object
print(UpdateRequirement.to_json())

# convert the object into a dict
update_requirement_dict = update_requirement_instance.to_dict()
# create an instance of UpdateRequirement from a dict
update_requirement_from_dict = UpdateRequirement.from_dict(update_requirement_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


