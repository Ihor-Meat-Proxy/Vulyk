# DatasetRowView


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**dataset_id** | **UUID** |  | 
**id** | **UUID** |  | 
**label** | **str** |  | [optional] 
**position** | **int** |  | 
**values** | **object** | Parameter name → value for this row. | 

## Example

```python
from vulyk_client.models.dataset_row_view import DatasetRowView

# TODO update the JSON string below
json = "{}"
# create an instance of DatasetRowView from a JSON string
dataset_row_view_instance = DatasetRowView.from_json(json)
# print the JSON string representation of the object
print(DatasetRowView.to_json())

# convert the object into a dict
dataset_row_view_dict = dataset_row_view_instance.to_dict()
# create an instance of DatasetRowView from a dict
dataset_row_view_from_dict = DatasetRowView.from_dict(dataset_row_view_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


