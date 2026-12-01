# ContentOptionList


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | [optional] 
**description** | **str** |  | [optional] 
**items** | [**List[ContentOptionListItem]**](ContentOptionListItem.md) |  | [optional] 
**key** | **str** |  | 
**name** | **str** |  | 

## Example

```python
from vulyk_client.models.content_option_list import ContentOptionList

# TODO update the JSON string below
json = "{}"
# create an instance of ContentOptionList from a JSON string
content_option_list_instance = ContentOptionList.from_json(json)
# print the JSON string representation of the object
print(ContentOptionList.to_json())

# convert the object into a dict
content_option_list_dict = content_option_list_instance.to_dict()
# create an instance of ContentOptionList from a dict
content_option_list_from_dict = ContentOptionList.from_dict(content_option_list_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


