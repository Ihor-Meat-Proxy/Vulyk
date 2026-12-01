# CreateOptionList


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | [optional] 
**description** | **str** |  | [optional] 
**items** | [**List[CreateOptionListItem]**](CreateOptionListItem.md) |  | [optional] 
**key** | **str** |  | 
**name** | **str** |  | 

## Example

```python
from vulyk_client.models.create_option_list import CreateOptionList

# TODO update the JSON string below
json = "{}"
# create an instance of CreateOptionList from a JSON string
create_option_list_instance = CreateOptionList.from_json(json)
# print the JSON string representation of the object
print(CreateOptionList.to_json())

# convert the object into a dict
create_option_list_dict = create_option_list_instance.to_dict()
# create an instance of CreateOptionList from a dict
create_option_list_from_dict = CreateOptionList.from_dict(create_option_list_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


