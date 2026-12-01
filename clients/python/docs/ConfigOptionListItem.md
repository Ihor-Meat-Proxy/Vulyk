# ConfigOptionListItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | 
**colour** | **str** |  | [optional] 
**deprecated** | **bool** |  | 
**description** | **str** |  | 
**key** | **str** |  | [optional] 
**label** | **str** |  | 
**sort_order** | **int** |  | 
**value** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.config_option_list_item import ConfigOptionListItem

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigOptionListItem from a JSON string
config_option_list_item_instance = ConfigOptionListItem.from_json(json)
# print the JSON string representation of the object
print(ConfigOptionListItem.to_json())

# convert the object into a dict
config_option_list_item_dict = config_option_list_item_instance.to_dict()
# create an instance of ConfigOptionListItem from a dict
config_option_list_item_from_dict = ConfigOptionListItem.from_dict(config_option_list_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


