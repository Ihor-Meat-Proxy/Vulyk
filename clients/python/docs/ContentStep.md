# ContentStep


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** |  | 
**data** | **str** |  | [optional] 
**expected_result** | **str** |  | [optional] 
**position** | **int** |  | 

## Example

```python
from vulyk_client.models.content_step import ContentStep

# TODO update the JSON string below
json = "{}"
# create an instance of ContentStep from a JSON string
content_step_instance = ContentStep.from_json(json)
# print the JSON string representation of the object
print(ContentStep.to_json())

# convert the object into a dict
content_step_dict = content_step_instance.to_dict()
# create an instance of ContentStep from a dict
content_step_from_dict = ContentStep.from_dict(content_step_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


