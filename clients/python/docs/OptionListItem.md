# OptionListItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | 
**colour** | **str** |  | [optional] 
**created_at** | **datetime** |  | 
**deprecated** | **bool** |  | 
**description** | **str** |  | 
**id** | **UUID** |  | 
**key** | **str** |  | [optional] 
**label** | **str** |  | 
**list_id** | **UUID** |  | 
**sort_order** | **int** |  | 
**updated_at** | **datetime** |  | 
**value** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.option_list_item import OptionListItem

# TODO update the JSON string below
json = "{}"
# create an instance of OptionListItem from a JSON string
option_list_item_instance = OptionListItem.from_json(json)
# print the JSON string representation of the object
print(OptionListItem.to_json())

# convert the object into a dict
option_list_item_dict = option_list_item_instance.to_dict()
# create an instance of OptionListItem from a dict
option_list_item_from_dict = OptionListItem.from_dict(option_list_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


