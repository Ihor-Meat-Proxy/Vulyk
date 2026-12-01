# ContextFileRef


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**language** | **str** |  | 
**path** | **str** |  | 
**reason** | **str** |  | 
**score** | **float** |  | 

## Example

```python
from vulyk_client.models.context_file_ref import ContextFileRef

# TODO update the JSON string below
json = "{}"
# create an instance of ContextFileRef from a JSON string
context_file_ref_instance = ContextFileRef.from_json(json)
# print the JSON string representation of the object
print(ContextFileRef.to_json())

# convert the object into a dict
context_file_ref_dict = context_file_ref_instance.to_dict()
# create an instance of ContextFileRef from a dict
context_file_ref_from_dict = ContextFileRef.from_dict(context_file_ref_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


