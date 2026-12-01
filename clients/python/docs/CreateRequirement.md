# CreateRequirement


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**acceptance_criteria** | **str** |  | [optional] 
**description** | **str** |  | [optional] 
**external_id** | **str** |  | [optional] 
**external_key** | **str** |  | [optional] 
**folder_id** | **UUID** |  | [optional] 
**metadata** | **object** |  | [optional] 
**source** | **str** |  | [optional] 
**title** | **str** |  | 
**url** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.create_requirement import CreateRequirement

# TODO update the JSON string below
json = "{}"
# create an instance of CreateRequirement from a JSON string
create_requirement_instance = CreateRequirement.from_json(json)
# print the JSON string representation of the object
print(CreateRequirement.to_json())

# convert the object into a dict
create_requirement_dict = create_requirement_instance.to_dict()
# create an instance of CreateRequirement from a dict
create_requirement_from_dict = CreateRequirement.from_dict(create_requirement_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


