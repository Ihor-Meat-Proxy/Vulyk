# AbandonRunRequest

Admin abandon of a stuck `in_progress` / `running` run.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**message** | **str** | Optional reason stored in &#x60;meta.cancel_message&#x60;. | [optional] 

## Example

```python
from vulyk_client.models.abandon_run_request import AbandonRunRequest

# TODO update the JSON string below
json = "{}"
# create an instance of AbandonRunRequest from a JSON string
abandon_run_request_instance = AbandonRunRequest.from_json(json)
# print the JSON string representation of the object
print(AbandonRunRequest.to_json())

# convert the object into a dict
abandon_run_request_dict = abandon_run_request_instance.to_dict()
# create an instance of AbandonRunRequest from a dict
abandon_run_request_from_dict = AbandonRunRequest.from_dict(abandon_run_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


