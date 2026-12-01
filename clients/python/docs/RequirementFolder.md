# RequirementFolder


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **datetime** |  | 
**direct_requirement_count** | **int** | Requirements whose &#x60;folder_id&#x60; is exactly this folder (no descendants). | [optional] 
**id** | **UUID** |  | 
**name** | **str** |  | 
**parent_id** | **UUID** |  | [optional] 
**project_id** | **UUID** |  | 
**requirement_count** | **int** | Recursive total: this folder + all descendant folders. | 
**sort_order** | **int** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.requirement_folder import RequirementFolder

# TODO update the JSON string below
json = "{}"
# create an instance of RequirementFolder from a JSON string
requirement_folder_instance = RequirementFolder.from_json(json)
# print the JSON string representation of the object
print(RequirementFolder.to_json())

# convert the object into a dict
requirement_folder_dict = requirement_folder_instance.to_dict()
# create an instance of RequirementFolder from a dict
requirement_folder_from_dict = RequirementFolder.from_dict(requirement_folder_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


