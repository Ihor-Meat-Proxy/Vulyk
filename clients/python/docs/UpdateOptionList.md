# UpdateOptionList


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | [optional] 
**description** | **str** |  | [optional] 
**key** | **str** |  | [optional] 
**name** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_option_list import UpdateOptionList

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateOptionList from a JSON string
update_option_list_instance = UpdateOptionList.from_json(json)
# print the JSON string representation of the object
print(UpdateOptionList.to_json())

# convert the object into a dict
update_option_list_dict = update_option_list_instance.to_dict()
# create an instance of UpdateOptionList from a dict
update_option_list_from_dict = UpdateOptionList.from_dict(update_option_list_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


