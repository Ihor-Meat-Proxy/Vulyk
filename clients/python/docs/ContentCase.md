# ContentCase


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**attachment_ids** | **List[str]** |  | [optional] 
**automation_id** | **str** |  | [optional] 
**custom_fields** | [**List[ContentFieldValue]**](ContentFieldValue.md) |  | [optional] 
**description** | **str** |  | [optional] 
**external_key** | **str** |  | [optional] 
**folder_path** | **List[str]** |  | [optional] 
**key** | **str** |  | 
**precondition** | **str** |  | [optional] 
**priority** | **str** |  | [optional] 
**sort_order** | **int** |  | [optional] 
**status** | **str** |  | [optional] 
**steps** | [**List[ContentStep]**](ContentStep.md) |  | [optional] 
**tags** | **List[str]** |  | [optional] 
**title** | **str** |  | 
**version** | **int** |  | [optional] 
**versions** | [**List[ContentCaseVersion]**](ContentCaseVersion.md) |  | [optional] 

## Example

```python
from vulyk_client.models.content_case import ContentCase

# TODO update the JSON string below
json = "{}"
# create an instance of ContentCase from a JSON string
content_case_instance = ContentCase.from_json(json)
# print the JSON string representation of the object
print(ContentCase.to_json())

# convert the object into a dict
content_case_dict = content_case_instance.to_dict()
# create an instance of ContentCase from a dict
content_case_from_dict = ContentCase.from_dict(content_case_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


