# DatasetParameter


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**dataset_id** | **UUID** |  | 
**id** | **UUID** |  | 
**name** | **str** |  | 
**position** | **int** |  | 

## Example

```python
from vulyk_client.models.dataset_parameter import DatasetParameter

# TODO update the JSON string below
json = "{}"
# create an instance of DatasetParameter from a JSON string
dataset_parameter_instance = DatasetParameter.from_json(json)
# print the JSON string representation of the object
print(DatasetParameter.to_json())

# convert the object into a dict
dataset_parameter_dict = dataset_parameter_instance.to_dict()
# create an instance of DatasetParameter from a dict
dataset_parameter_from_dict = DatasetParameter.from_dict(dataset_parameter_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


