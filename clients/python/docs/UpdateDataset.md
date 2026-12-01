# UpdateDataset

Partial update. When `parameters` or `rows` is present, that side is replaced.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **str** |  | [optional] 
**name** | **str** |  | [optional] 
**parameters** | [**List[CreateDatasetParameter]**](CreateDatasetParameter.md) |  | [optional] 
**rows** | [**List[CreateDatasetRow]**](CreateDatasetRow.md) |  | [optional] 

## Example

```python
from vulyk_client.models.update_dataset import UpdateDataset

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateDataset from a JSON string
update_dataset_instance = UpdateDataset.from_json(json)
# print the JSON string representation of the object
print(UpdateDataset.to_json())

# convert the object into a dict
update_dataset_dict = update_dataset_instance.to_dict()
# create an instance of UpdateDataset from a dict
update_dataset_from_dict = UpdateDataset.from_dict(update_dataset_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


