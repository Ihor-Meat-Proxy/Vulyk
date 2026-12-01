# ContentCaseVersion


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**change_summary** | **str** |  | [optional] 
**snapshot** | **object** |  | 
**version** | **int** |  | 

## Example

```python
from vulyk_client.models.content_case_version import ContentCaseVersion

# TODO update the JSON string below
json = "{}"
# create an instance of ContentCaseVersion from a JSON string
content_case_version_instance = ContentCaseVersion.from_json(json)
# print the JSON string representation of the object
print(ContentCaseVersion.to_json())

# convert the object into a dict
content_case_version_dict = content_case_version_instance.to_dict()
# create an instance of ContentCaseVersion from a dict
content_case_version_from_dict = ContentCaseVersion.from_dict(content_case_version_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


