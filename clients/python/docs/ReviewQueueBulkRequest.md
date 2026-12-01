# ReviewQueueBulkRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** | &#x60;accept&#x60; sets status &#x60;ready&#x60; (after optional per-item patches). &#x60;reject&#x60; **deletes** the draft case (clear “discard from queue” semantics; use normal case APIs to deprecate already-accepted cases). | 
**items** | [**List[ReviewQueueBulkItem]**](ReviewQueueBulkItem.md) |  | 

## Example

```python
from vulyk_client.models.review_queue_bulk_request import ReviewQueueBulkRequest

# TODO update the JSON string below
json = "{}"
# create an instance of ReviewQueueBulkRequest from a JSON string
review_queue_bulk_request_instance = ReviewQueueBulkRequest.from_json(json)
# print the JSON string representation of the object
print(ReviewQueueBulkRequest.to_json())

# convert the object into a dict
review_queue_bulk_request_dict = review_queue_bulk_request_instance.to_dict()
# create an instance of ReviewQueueBulkRequest from a dict
review_queue_bulk_request_from_dict = ReviewQueueBulkRequest.from_dict(review_queue_bulk_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


