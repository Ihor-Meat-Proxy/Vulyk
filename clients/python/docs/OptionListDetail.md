# OptionListDetail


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
**items** | [**List[OptionListItem]**](OptionListItem.md) |  | 

## Example

```python
from vulyk_client.models.option_list_detail import OptionListDetail

# TODO update the JSON string below
json = "{}"
# create an instance of OptionListDetail from a JSON string
option_list_detail_instance = OptionListDetail.from_json(json)
# print the JSON string representation of the object
print(OptionListDetail.to_json())

# convert the object into a dict
option_list_detail_dict = option_list_detail_instance.to_dict()
# create an instance of OptionListDetail from a dict
option_list_detail_from_dict = OptionListDetail.from_dict(option_list_detail_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


