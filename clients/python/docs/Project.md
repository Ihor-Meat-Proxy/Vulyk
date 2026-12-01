# Project


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_key_prefix** | **str** | Auto-derived uppercase initials used for case keys (e.g. KOC). | 
**ci_unmatched_policy** | **str** | Unmatched CI result policy: &#x60;off&#x60;, &#x60;create_passed&#x60;, &#x60;create_all&#x60;, &#x60;fail_unmatched&#x60;. | [optional] 
**created_at** | **datetime** |  | 
**description** | **str** |  | 
**id** | **UUID** |  | 
**is_sample** | **bool** | Seeded demo project (admin can remove/re-seed). | [optional] 
**key** | **str** |  | 
**name** | **str** |  | 
**next_case_number** | **int** | Monotonic counter; next allocated case uses this+1. Never decreases. | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.project import Project

# TODO update the JSON string below
json = "{}"
# create an instance of Project from a JSON string
project_instance = Project.from_json(json)
# print the JSON string representation of the object
print(Project.to_json())

# convert the object into a dict
project_dict = project_instance.to_dict()
# create an instance of Project from a dict
project_from_dict = Project.from_dict(project_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


