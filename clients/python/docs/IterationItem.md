# IterationItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | 
**id** | **UUID** |  | 
**iteration_id** | **UUID** |  | 
**sort_order** | **int** |  | 
**status** | **str** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.iteration_item import IterationItem

# TODO update the JSON string below
json = "{}"
# create an instance of IterationItem from a JSON string
iteration_item_instance = IterationItem.from_json(json)
# print the JSON string representation of the object
print(IterationItem.to_json())

# convert the object into a dict
iteration_item_dict = iteration_item_instance.to_dict()
# create an instance of IterationItem from a dict
iteration_item_from_dict = IterationItem.from_dict(iteration_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


