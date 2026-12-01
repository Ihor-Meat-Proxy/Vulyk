# UpdateProject


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_key_prefix** | **str** | Editable only before any cases exist (next_case_number &#x3D;&#x3D; 0 and no cases/tombstones). | [optional] 
**ci_unmatched_policy** | **str** | Unmatched CI result policy: &#x60;off&#x60;, &#x60;create_passed&#x60;, &#x60;create_all&#x60;, &#x60;fail_unmatched&#x60;. | [optional] 
**description** | **str** |  | [optional] 
**name** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_project import UpdateProject

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateProject from a JSON string
update_project_instance = UpdateProject.from_json(json)
# print the JSON string representation of the object
print(UpdateProject.to_json())

# convert the object into a dict
update_project_dict = update_project_instance.to_dict()
# create an instance of UpdateProject from a dict
update_project_from_dict = UpdateProject.from_dict(update_project_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


