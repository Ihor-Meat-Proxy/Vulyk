# RunItemView


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_key** | **str** |  | 
**case_priority** | **str** |  | 
**case_title** | **str** |  | 
**item** | [**RunItem**](RunItem.md) |  | 

## Example

```python
from vulyk_client.models.run_item_view import RunItemView

# TODO update the JSON string below
json = "{}"
# create an instance of RunItemView from a JSON string
run_item_view_instance = RunItemView.from_json(json)
# print the JSON string representation of the object
print(RunItemView.to_json())

# convert the object into a dict
run_item_view_dict = run_item_view_instance.to_dict()
# create an instance of RunItemView from a dict
run_item_view_from_dict = RunItemView.from_dict(run_item_view_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


