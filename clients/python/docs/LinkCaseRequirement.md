# LinkCaseRequirement


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | 
**requirement_id** | **UUID** |  | 

## Example

```python
from vulyk_client.models.link_case_requirement import LinkCaseRequirement

# TODO update the JSON string below
json = "{}"
# create an instance of LinkCaseRequirement from a JSON string
link_case_requirement_instance = LinkCaseRequirement.from_json(json)
# print the JSON string representation of the object
print(LinkCaseRequirement.to_json())

# convert the object into a dict
link_case_requirement_dict = link_case_requirement_instance.to_dict()
# create an instance of LinkCaseRequirement from a dict
link_case_requirement_from_dict = LinkCaseRequirement.from_dict(link_case_requirement_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


