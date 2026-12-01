# ProjectDocument


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**content** | **str** | Omitted from list responses when empty; always present on create/get. | [optional] 
**content_type** | **str** |  | 
**created_at** | **datetime** |  | 
**created_by** | **UUID** |  | [optional] 
**id** | **UUID** |  | 
**name** | **str** |  | 
**project_id** | **UUID** |  | 
**size_bytes** | **int** |  | 

## Example

```python
from vulyk_client.models.project_document import ProjectDocument

# TODO update the JSON string below
json = "{}"
# create an instance of ProjectDocument from a JSON string
project_document_instance = ProjectDocument.from_json(json)
# print the JSON string representation of the object
print(ProjectDocument.to_json())

# convert the object into a dict
project_document_dict = project_document_instance.to_dict()
# create an instance of ProjectDocument from a dict
project_document_from_dict = ProjectDocument.from_dict(project_document_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


