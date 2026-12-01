# RequirementLink


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | 
**external_id** | **str** |  | 
**external_key** | **str** |  | 
**requirement_id** | **UUID** |  | 

## Example

```python
from vulyk_client.models.requirement_link import RequirementLink

# TODO update the JSON string below
json = "{}"
# create an instance of RequirementLink from a JSON string
requirement_link_instance = RequirementLink.from_json(json)
# print the JSON string representation of the object
print(RequirementLink.to_json())

# convert the object into a dict
requirement_link_dict = requirement_link_instance.to_dict()
# create an instance of RequirementLink from a dict
requirement_link_from_dict = RequirementLink.from_dict(requirement_link_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


