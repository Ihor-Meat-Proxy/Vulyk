# RunResultAttachment


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**content_type** | **str** |  | 
**filename** | **str** |  | 
**id** | **UUID** |  | 
**size_bytes** | **int** |  | 

## Example

```python
from vulyk_client.models.run_result_attachment import RunResultAttachment

# TODO update the JSON string below
json = "{}"
# create an instance of RunResultAttachment from a JSON string
run_result_attachment_instance = RunResultAttachment.from_json(json)
# print the JSON string representation of the object
print(RunResultAttachment.to_json())

# convert the object into a dict
run_result_attachment_dict = run_result_attachment_instance.to_dict()
# create an instance of RunResultAttachment from a dict
run_result_attachment_from_dict = RunResultAttachment.from_dict(run_result_attachment_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


