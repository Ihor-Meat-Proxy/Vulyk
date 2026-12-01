# LlmContextPreviewResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[LlmContextPreviewItem]**](LlmContextPreviewItem.md) |  | 
**selected_approx_tokens** | **int** |  | 
**token_budget** | **int** |  | 
**total_approx_tokens** | **int** |  | 

## Example

```python
from vulyk_client.models.llm_context_preview_response import LlmContextPreviewResponse

# TODO update the JSON string below
json = "{}"
# create an instance of LlmContextPreviewResponse from a JSON string
llm_context_preview_response_instance = LlmContextPreviewResponse.from_json(json)
# print the JSON string representation of the object
print(LlmContextPreviewResponse.to_json())

# convert the object into a dict
llm_context_preview_response_dict = llm_context_preview_response_instance.to_dict()
# create an instance of LlmContextPreviewResponse from a dict
llm_context_preview_response_from_dict = LlmContextPreviewResponse.from_dict(llm_context_preview_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


