# ProjectCiTokenPublic


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **datetime** |  | 
**id** | **UUID** |  | 
**last_used_at** | **datetime** |  | [optional] 
**name** | **str** |  | 
**project_id** | **UUID** |  | 
**revoked_at** | **datetime** |  | [optional] 
**token_prefix** | **str** |  | 

## Example

```python
from vulyk_client.models.project_ci_token_public import ProjectCiTokenPublic

# TODO update the JSON string below
json = "{}"
# create an instance of ProjectCiTokenPublic from a JSON string
project_ci_token_public_instance = ProjectCiTokenPublic.from_json(json)
# print the JSON string representation of the object
print(ProjectCiTokenPublic.to_json())

# convert the object into a dict
project_ci_token_public_dict = project_ci_token_public_instance.to_dict()
# create an instance of ProjectCiTokenPublic from a dict
project_ci_token_public_from_dict = ProjectCiTokenPublic.from_dict(project_ci_token_public_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


