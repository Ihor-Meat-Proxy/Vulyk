# OptionList


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | 
**created_at** | **datetime** |  | 
**description** | **str** |  | 
**id** | **UUID** |  | 
**key** | **str** |  | 
**name** | **str** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.option_list import OptionList

# TODO update the JSON string below
json = "{}"
# create an instance of OptionList from a JSON string
option_list_instance = OptionList.from_json(json)
# print the JSON string representation of the object
print(OptionList.to_json())

# convert the object into a dict
option_list_dict = option_list_instance.to_dict()
# create an instance of OptionList from a dict
option_list_from_dict = OptionList.from_dict(option_list_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


