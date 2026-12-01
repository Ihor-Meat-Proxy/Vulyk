# RemotePullRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**head_sha** | **str** |  | [optional] 
**html_url** | **str** |  | [optional] 
**number** | **int** |  | 
**source_branch** | **str** |  | 
**state** | **str** |  | 
**target_branch** | **str** |  | 
**title** | **str** |  | 
**updated_at** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.remote_pull_request import RemotePullRequest

# TODO update the JSON string below
json = "{}"
# create an instance of RemotePullRequest from a JSON string
remote_pull_request_instance = RemotePullRequest.from_json(json)
# print the JSON string representation of the object
print(RemotePullRequest.to_json())

# convert the object into a dict
remote_pull_request_dict = remote_pull_request_instance.to_dict()
# create an instance of RemotePullRequest from a dict
remote_pull_request_from_dict = RemotePullRequest.from_dict(remote_pull_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


