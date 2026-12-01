# CreateOptionListItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | [optional] 
**colour** | **str** |  | [optional] 
**deprecated** | **bool** |  | [optional] 
**description** | **str** |  | [optional] 
**key** | **str** |  | [optional] 
**label** | **str** |  | 
**sort_order** | **int** |  | [optional] 
**value** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.create_option_list_item import CreateOptionListItem

# TODO update the JSON string below
json = "{}"
# create an instance of CreateOptionListItem from a JSON string
create_option_list_item_instance = CreateOptionListItem.from_json(json)
# print the JSON string representation of the object
print(CreateOptionListItem.to_json())

# convert the object into a dict
create_option_list_item_dict = create_option_list_item_instance.to_dict()
# create an instance of CreateOptionListItem from a dict
create_option_list_item_from_dict = CreateOptionListItem.from_dict(create_option_list_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


