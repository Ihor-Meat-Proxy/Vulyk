# CreateDatasetRow


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**label** | **str** |  | [optional] 
**values** | **object** | Parameter name → value. Missing keys become empty strings. | [optional] 

## Example

```python
from vulyk_client.models.create_dataset_row import CreateDatasetRow

# TODO update the JSON string below
json = "{}"
# create an instance of CreateDatasetRow from a JSON string
create_dataset_row_instance = CreateDatasetRow.from_json(json)
# print the JSON string representation of the object
print(CreateDatasetRow.to_json())

# convert the object into a dict
create_dataset_row_dict = create_dataset_row_instance.to_dict()
# create an instance of CreateDatasetRow from a dict
create_dataset_row_from_dict = CreateDatasetRow.from_dict(create_dataset_row_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


