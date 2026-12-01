# ReviewQueueItem

Draft case awaiting AI review (`GET …/llm/review-queue`).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case** | [**TestCase**](TestCase.md) |  | 
**generation** | [**CaseGenerationSource**](CaseGenerationSource.md) |  | 
**steps** | [**List[TestStep]**](TestStep.md) |  | 

## Example

```python
from vulyk_client.models.review_queue_item import ReviewQueueItem

# TODO update the JSON string below
json = "{}"
# create an instance of ReviewQueueItem from a JSON string
review_queue_item_instance = ReviewQueueItem.from_json(json)
# print the JSON string representation of the object
print(ReviewQueueItem.to_json())

# convert the object into a dict
review_queue_item_dict = review_queue_item_instance.to_dict()
# create an instance of ReviewQueueItem from a dict
review_queue_item_from_dict = ReviewQueueItem.from_dict(review_queue_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


