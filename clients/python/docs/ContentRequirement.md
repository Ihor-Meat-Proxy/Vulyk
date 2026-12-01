# ContentRequirement


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**acceptance_criteria** | **str** |  | [optional] 
**case_keys** | **List[str]** |  | [optional] 
**custom_fields** | [**List[ContentFieldValue]**](ContentFieldValue.md) |  | [optional] 
**description** | **str** |  | [optional] 
**external_id** | **str** |  | [optional] 
**external_key** | **str** |  | [optional] 
**folder_path** | **List[str]** |  | [optional] 
**source** | **str** |  | [optional] 
**title** | **str** |  | 
**url** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.content_requirement import ContentRequirement

# TODO update the JSON string below
json = "{}"
# create an instance of ContentRequirement from a JSON string
content_requirement_instance = ContentRequirement.from_json(json)
# print the JSON string representation of the object
print(ContentRequirement.to_json())

# convert the object into a dict
content_requirement_dict = content_requirement_instance.to_dict()
# create an instance of ContentRequirement from a dict
content_requirement_from_dict = ContentRequirement.from_dict(content_requirement_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


