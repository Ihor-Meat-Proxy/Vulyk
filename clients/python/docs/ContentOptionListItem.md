# ContentOptionListItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | [optional] 
**colour** | **str** |  | [optional] 
**deprecated** | **bool** |  | [optional] 
**key** | **str** |  | [optional] 
**label** | **str** |  | 
**sort_order** | **int** |  | [optional] 
**value** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.content_option_list_item import ContentOptionListItem

# TODO update the JSON string below
json = "{}"
# create an instance of ContentOptionListItem from a JSON string
content_option_list_item_instance = ContentOptionListItem.from_json(json)
# print the JSON string representation of the object
print(ContentOptionListItem.to_json())

# convert the object into a dict
content_option_list_item_dict = content_option_list_item_instance.to_dict()
# create an instance of ContentOptionListItem from a dict
content_option_list_item_from_dict = ContentOptionListItem.from_dict(content_option_list_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


