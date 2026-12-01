# CreateProjectCiTokenResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**secret** | **str** | Plaintext — shown once. Prefer env &#x60;VULYK_CI_TOKEN&#x60; / &#x60;VULYK_API_TOKEN&#x60;. | 
**token** | [**ProjectCiTokenPublic**](ProjectCiTokenPublic.md) |  | 

## Example

```python
from vulyk_client.models.create_project_ci_token_response import CreateProjectCiTokenResponse

# TODO update the JSON string below
json = "{}"
# create an instance of CreateProjectCiTokenResponse from a JSON string
create_project_ci_token_response_instance = CreateProjectCiTokenResponse.from_json(json)
# print the JSON string representation of the object
print(CreateProjectCiTokenResponse.to_json())

# convert the object into a dict
create_project_ci_token_response_dict = create_project_ci_token_response_instance.to_dict()
# create an instance of CreateProjectCiTokenResponse from a dict
create_project_ci_token_response_from_dict = CreateProjectCiTokenResponse.from_dict(create_project_ci_token_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


