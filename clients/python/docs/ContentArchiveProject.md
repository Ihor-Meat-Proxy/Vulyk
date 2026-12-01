# ContentArchiveProject


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_key_prefix** | **str** |  | 
**ci_unmatched_policy** | **str** | Unmatched CI policy; defaults to &#x60;off&#x60; for older archives. | [optional] 
**description** | **str** |  | 
**key** | **str** |  | 
**name** | **str** |  | 
**next_case_number** | **int** |  | 

## Example

```python
from vulyk_client.models.content_archive_project import ContentArchiveProject

# TODO update the JSON string below
json = "{}"
# create an instance of ContentArchiveProject from a JSON string
content_archive_project_instance = ContentArchiveProject.from_json(json)
# print the JSON string representation of the object
print(ContentArchiveProject.to_json())

# convert the object into a dict
content_archive_project_dict = content_archive_project_instance.to_dict()
# create an instance of ContentArchiveProject from a dict
content_archive_project_from_dict = ContentArchiveProject.from_dict(content_archive_project_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


