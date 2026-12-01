# IterationItemView


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_key** | **str** |  | 
**case_priority** | **str** |  | 
**case_title** | **str** |  | 
**item** | [**IterationItem**](IterationItem.md) |  | 

## Example

```python
from vulyk_client.models.iteration_item_view import IterationItemView

# TODO update the JSON string below
json = "{}"
# create an instance of IterationItemView from a JSON string
iteration_item_view_instance = IterationItemView.from_json(json)
# print the JSON string representation of the object
print(IterationItemView.to_json())

# convert the object into a dict
iteration_item_view_dict = iteration_item_view_instance.to_dict()
# create an instance of IterationItemView from a dict
iteration_item_view_from_dict = IterationItemView.from_dict(iteration_item_view_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


