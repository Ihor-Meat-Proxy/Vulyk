# ConfigChangeItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** |  | 
**detail** | **str** |  | 
**key** | **str** |  | 
**kind** | **str** |  | 

## Example

```python
from vulyk_client.models.config_change_item import ConfigChangeItem

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigChangeItem from a JSON string
config_change_item_instance = ConfigChangeItem.from_json(json)
# print the JSON string representation of the object
print(ConfigChangeItem.to_json())

# convert the object into a dict
config_change_item_dict = config_change_item_instance.to_dict()
# create an instance of ConfigChangeItem from a dict
config_change_item_from_dict = ConfigChangeItem.from_dict(config_change_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


