# CreateRequirementFolder


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **str** |  | 
**parent_id** | **UUID** |  | [optional] 
**sort_order** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.create_requirement_folder import CreateRequirementFolder

# TODO update the JSON string below
json = "{}"
# create an instance of CreateRequirementFolder from a JSON string
create_requirement_folder_instance = CreateRequirementFolder.from_json(json)
# print the JSON string representation of the object
print(CreateRequirementFolder.to_json())

# convert the object into a dict
create_requirement_folder_dict = create_requirement_folder_instance.to_dict()
# create an instance of CreateRequirementFolder from a dict
create_requirement_folder_from_dict = CreateRequirementFolder.from_dict(create_requirement_folder_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


