# DiffPreviewRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**base_ref** | **str** | Compare base (e.g. &#x60;main&#x60;). Ignored when &#x60;pull_number&#x60; is set (uses PR target). | [optional] 
**exclude_paths** | **List[str]** |  | [optional] 
**head_ref** | **str** | Compare head (branch or SHA). Ignored when &#x60;pull_number&#x60; is set (uses PR head). | [optional] 
**include_paths** | **List[str]** |  | [optional] 
**pull_number** | **int** | Open PR/MR number (GitHub/Gitea/Forgejo) or MR iid (GitLab). | [optional] 
**repo_id** | **UUID** |  | 
**token_budget** | **int** | Soft token budget for the preview selection (default 8000). | [optional] 

## Example

```python
from vulyk_client.models.diff_preview_request import DiffPreviewRequest

# TODO update the JSON string below
json = "{}"
# create an instance of DiffPreviewRequest from a JSON string
diff_preview_request_instance = DiffPreviewRequest.from_json(json)
# print the JSON string representation of the object
print(DiffPreviewRequest.to_json())

# convert the object into a dict
diff_preview_request_dict = diff_preview_request_instance.to_dict()
# create an instance of DiffPreviewRequest from a dict
diff_preview_request_from_dict = DiffPreviewRequest.from_dict(diff_preview_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


