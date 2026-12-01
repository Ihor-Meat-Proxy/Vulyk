# ReviewQueueBulkItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | 
**description** | **str** |  | [optional] 
**precondition** | **str** |  | [optional] 
**priority** | **str** |  | [optional] 
**steps** | [**List[CreateStep]**](CreateStep.md) |  | [optional] 
**title** | **str** | Optional title patch applied before accept. | [optional] 

## Example

```python
from vulyk_client.models.review_queue_bulk_item import ReviewQueueBulkItem

# TODO update the JSON string below
json = "{}"
# create an instance of ReviewQueueBulkItem from a JSON string
review_queue_bulk_item_instance = ReviewQueueBulkItem.from_json(json)
# print the JSON string representation of the object
print(ReviewQueueBulkItem.to_json())

# convert the object into a dict
review_queue_bulk_item_dict = review_queue_bulk_item_instance.to_dict()
# create an instance of ReviewQueueBulkItem from a dict
review_queue_bulk_item_from_dict = ReviewQueueBulkItem.from_dict(review_queue_bulk_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


