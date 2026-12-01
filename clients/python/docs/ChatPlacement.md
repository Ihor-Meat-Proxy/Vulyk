# ChatPlacement


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**folder_id** | **UUID** | Suite id for cases; requirement folder id for requirements. | [optional] 
**folder_path** | **str** |  | 
**new_folder_name** | **str** | When set, create this folder (under parent &#x60;folder_id&#x60;) before inserting. | [optional] 
**project_id** | **UUID** |  | 
**reason** | **str** |  | 

## Example

```python
from vulyk_client.models.chat_placement import ChatPlacement

# TODO update the JSON string below
json = "{}"
# create an instance of ChatPlacement from a JSON string
chat_placement_instance = ChatPlacement.from_json(json)
# print the JSON string representation of the object
print(ChatPlacement.to_json())

# convert the object into a dict
chat_placement_dict = chat_placement_instance.to_dict()
# create an instance of ChatPlacement from a dict
chat_placement_from_dict = ChatPlacement.from_dict(chat_placement_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


