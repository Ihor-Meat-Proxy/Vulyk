# CreateProjectDocument


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**content** | **str** |  | 
**content_type** | **str** | &#x60;text/plain&#x60; or &#x60;text/markdown&#x60; (aliases accepted). | [optional] 
**name** | **str** |  | 

## Example

```python
from vulyk_client.models.create_project_document import CreateProjectDocument

# TODO update the JSON string below
json = "{}"
# create an instance of CreateProjectDocument from a JSON string
create_project_document_instance = CreateProjectDocument.from_json(json)
# print the JSON string representation of the object
print(CreateProjectDocument.to_json())

# convert the object into a dict
create_project_document_dict = create_project_document_instance.to_dict()
# create an instance of CreateProjectDocument from a dict
create_project_document_from_dict = CreateProjectDocument.from_dict(create_project_document_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


