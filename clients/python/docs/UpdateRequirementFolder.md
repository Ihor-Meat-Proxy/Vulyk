# UpdateRequirementFolder


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**clear_parent** | **bool** | When true, move folder to project root (parent_id &#x3D; NULL). | [optional] 
**name** | **str** |  | [optional] 
**parent_id** | **UUID** |  | [optional] 
**sort_order** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.update_requirement_folder import UpdateRequirementFolder

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateRequirementFolder from a JSON string
update_requirement_folder_instance = UpdateRequirementFolder.from_json(json)
# print the JSON string representation of the object
print(UpdateRequirementFolder.to_json())

# convert the object into a dict
update_requirement_folder_dict = update_requirement_folder_instance.to_dict()
# create an instance of UpdateRequirementFolder from a dict
update_requirement_folder_from_dict = UpdateRequirementFolder.from_dict(update_requirement_folder_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


