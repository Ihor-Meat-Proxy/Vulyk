# ConfigOptionList


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | 
**description** | **str** |  | 
**items** | [**List[ConfigOptionListItem]**](ConfigOptionListItem.md) |  | 
**key** | **str** |  | 
**name** | **str** |  | 

## Example

```python
from vulyk_client.models.config_option_list import ConfigOptionList

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigOptionList from a JSON string
config_option_list_instance = ConfigOptionList.from_json(json)
# print the JSON string representation of the object
print(ConfigOptionList.to_json())

# convert the object into a dict
config_option_list_dict = config_option_list_instance.to_dict()
# create an instance of ConfigOptionList from a dict
config_option_list_from_dict = ConfigOptionList.from_dict(config_option_list_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


