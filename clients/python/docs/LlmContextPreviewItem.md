# LlmContextPreviewItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**approx_tokens** | **int** |  | 
**id** | **UUID** | Requirement / case / document UUID when applicable. | [optional] 
**kind** | [**LlmContextItemKind**](LlmContextItemKind.md) |  | 
**path** | **str** | Repo file path or document/requirement/case label. | [optional] 
**selected** | **bool** |  | 
**title** | **str** |  | [optional] 
**truncated** | **bool** | True when content was truncated to fit caps / budget. | [optional] 

## Example

```python
from vulyk_client.models.llm_context_preview_item import LlmContextPreviewItem

# TODO update the JSON string below
json = "{}"
# create an instance of LlmContextPreviewItem from a JSON string
llm_context_preview_item_instance = LlmContextPreviewItem.from_json(json)
# print the JSON string representation of the object
print(LlmContextPreviewItem.to_json())

# convert the object into a dict
llm_context_preview_item_dict = llm_context_preview_item_instance.to_dict()
# create an instance of LlmContextPreviewItem from a dict
llm_context_preview_item_from_dict = LlmContextPreviewItem.from_dict(llm_context_preview_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


