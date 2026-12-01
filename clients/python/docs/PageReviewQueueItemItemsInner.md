# PageReviewQueueItemItemsInner

Draft case awaiting AI review (`GET …/llm/review-queue`).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case** | [**TestCase**](TestCase.md) |  | 
**generation** | [**CaseGenerationSource**](CaseGenerationSource.md) |  | 
**steps** | [**List[TestStep]**](TestStep.md) |  | 

## Example

```python
from vulyk_client.models.page_review_queue_item_items_inner import PageReviewQueueItemItemsInner

# TODO update the JSON string below
json = "{}"
# create an instance of PageReviewQueueItemItemsInner from a JSON string
page_review_queue_item_items_inner_instance = PageReviewQueueItemItemsInner.from_json(json)
# print the JSON string representation of the object
print(PageReviewQueueItemItemsInner.to_json())

# convert the object into a dict
page_review_queue_item_items_inner_dict = page_review_queue_item_items_inner_instance.to_dict()
# create an instance of PageReviewQueueItemItemsInner from a dict
page_review_queue_item_items_inner_from_dict = PageReviewQueueItemItemsInner.from_dict(page_review_queue_item_items_inner_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


