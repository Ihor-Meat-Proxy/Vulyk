# RemoteIssue


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**external_id** | **str** |  | 
**external_key** | **str** |  | 
**raw** | **object** |  | [optional] 
**url** | **str** |  | 

## Example

```python
from vulyk_client.models.remote_issue import RemoteIssue

# TODO update the JSON string below
json = "{}"
# create an instance of RemoteIssue from a JSON string
remote_issue_instance = RemoteIssue.from_json(json)
# print the JSON string representation of the object
print(RemoteIssue.to_json())

# convert the object into a dict
remote_issue_dict = remote_issue_instance.to_dict()
# create an instance of RemoteIssue from a dict
remote_issue_from_dict = RemoteIssue.from_dict(remote_issue_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


