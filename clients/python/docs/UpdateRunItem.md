# UpdateRunItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**assignee** | **str** |  | [optional] 
**comment** | **str** |  | [optional] 
**status** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_run_item import UpdateRunItem

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateRunItem from a JSON string
update_run_item_instance = UpdateRunItem.from_json(json)
# print the JSON string representation of the object
print(UpdateRunItem.to_json())

# convert the object into a dict
update_run_item_dict = update_run_item_instance.to_dict()
# create an instance of UpdateRunItem from a dict
update_run_item_from_dict = UpdateRunItem.from_dict(update_run_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


