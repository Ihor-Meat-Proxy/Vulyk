# PageReviewQueueItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[PageReviewQueueItemItemsInner]**](PageReviewQueueItemItemsInner.md) |  | 
**limit** | **int** |  | 
**offset** | **int** |  | 
**total** | **int** |  | 

## Example

```python
from vulyk_client.models.page_review_queue_item import PageReviewQueueItem

# TODO update the JSON string below
json = "{}"
# create an instance of PageReviewQueueItem from a JSON string
page_review_queue_item_instance = PageReviewQueueItem.from_json(json)
# print the JSON string representation of the object
print(PageReviewQueueItem.to_json())

# convert the object into a dict
page_review_queue_item_dict = page_review_queue_item_instance.to_dict()
# create an instance of PageReviewQueueItem from a dict
page_review_queue_item_from_dict = PageReviewQueueItem.from_dict(page_review_queue_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


