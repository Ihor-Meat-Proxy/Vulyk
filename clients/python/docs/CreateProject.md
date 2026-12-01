# CreateProject


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_key_prefix** | **str** | Optional override for case key prefix (must be unique). Derived from name when omitted. | [optional] 
**ci_unmatched_policy** | **str** | Optional unmatched CI policy (defaults to &#x60;off&#x60;). | [optional] 
**description** | **str** |  | [optional] 
**key** | **str** | Uppercase project key, e.g. DEMO. Derived from &#x60;name&#x60; (same initials rules as &#x60;case_key_prefix&#x60;) when omitted. | [optional] 
**name** | **str** |  | 

## Example

```python
from vulyk_client.models.create_project import CreateProject

# TODO update the JSON string below
json = "{}"
# create an instance of CreateProject from a JSON string
create_project_instance = CreateProject.from_json(json)
# print the JSON string representation of the object
print(CreateProject.to_json())

# convert the object into a dict
create_project_dict = create_project_instance.to_dict()
# create an instance of CreateProject from a dict
create_project_from_dict = CreateProject.from_dict(create_project_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


