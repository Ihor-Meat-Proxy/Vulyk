# ReviewQueueBulkResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** |  | 
**affected** | **int** |  | 
**case_ids** | **List[UUID]** |  | 

## Example

```python
from vulyk_client.models.review_queue_bulk_response import ReviewQueueBulkResponse

# TODO update the JSON string below
json = "{}"
# create an instance of ReviewQueueBulkResponse from a JSON string
review_queue_bulk_response_instance = ReviewQueueBulkResponse.from_json(json)
# print the JSON string representation of the object
print(ReviewQueueBulkResponse.to_json())

# convert the object into a dict
review_queue_bulk_response_dict = review_queue_bulk_response_instance.to_dict()
# create an instance of ReviewQueueBulkResponse from a dict
review_queue_bulk_response_from_dict = ReviewQueueBulkResponse.from_dict(review_queue_bulk_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


