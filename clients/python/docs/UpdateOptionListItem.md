# UpdateOptionListItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | [optional] 
**colour** | **str** |  | [optional] 
**deprecated** | **bool** |  | [optional] 
**description** | **str** |  | [optional] 
**key** | **str** |  | [optional] 
**label** | **str** |  | [optional] 
**sort_order** | **int** |  | [optional] 
**value** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_option_list_item import UpdateOptionListItem

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateOptionListItem from a JSON string
update_option_list_item_instance = UpdateOptionListItem.from_json(json)
# print the JSON string representation of the object
print(UpdateOptionListItem.to_json())

# convert the object into a dict
update_option_list_item_dict = update_option_list_item_instance.to_dict()
# create an instance of UpdateOptionListItem from a dict
update_option_list_item_from_dict = UpdateOptionListItem.from_dict(update_option_list_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


