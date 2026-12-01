# DiffPreviewResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**base_ref** | **str** |  | 
**base_sha** | **str** |  | [optional] 
**files** | [**List[DiffFileEntry]**](DiffFileEntry.md) |  | 
**head_ref** | **str** |  | 
**head_sha** | **str** |  | [optional] 
**pull_number** | **int** |  | [optional] 
**pull_url** | **str** |  | [optional] 
**selected_approx_tokens** | **int** |  | 
**selected_files** | [**List[DiffFileEntry]**](DiffFileEntry.md) |  | 
**token_budget** | **int** |  | 
**total_approx_tokens** | **int** |  | 

## Example

```python
from vulyk_client.models.diff_preview_response import DiffPreviewResponse

# TODO update the JSON string below
json = "{}"
# create an instance of DiffPreviewResponse from a JSON string
diff_preview_response_instance = DiffPreviewResponse.from_json(json)
# print the JSON string representation of the object
print(DiffPreviewResponse.to_json())

# convert the object into a dict
diff_preview_response_dict = diff_preview_response_instance.to_dict()
# create an instance of DiffPreviewResponse from a dict
diff_preview_response_from_dict = DiffPreviewResponse.from_dict(diff_preview_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


