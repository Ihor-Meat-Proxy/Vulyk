# CloneCase

Optional overrides when cloning a case (`POST …/cases/{case_id}/clone`).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**clear_suite** | **bool** | When true, place the clone at project root (unfiled), ignoring &#x60;suite_id&#x60;. | [optional] 
**suite_id** | **UUID** | Place the clone in this suite. Omit to keep the source case&#39;s suite. | [optional] 

## Example

```python
from vulyk_client.models.clone_case import CloneCase

# TODO update the JSON string below
json = "{}"
# create an instance of CloneCase from a JSON string
clone_case_instance = CloneCase.from_json(json)
# print the JSON string representation of the object
print(CloneCase.to_json())

# convert the object into a dict
clone_case_dict = clone_case_instance.to_dict()
# create an instance of CloneCase from a dict
clone_case_from_dict = CloneCase.from_dict(clone_case_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


