# SlowTestSummary


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | 
**case_key** | **str** |  | 
**case_title** | **str** |  | 
**duration_ms** | **int** |  | 
**status** | **str** |  | 

## Example

```python
from vulyk_client.models.slow_test_summary import SlowTestSummary

# TODO update the JSON string below
json = "{}"
# create an instance of SlowTestSummary from a JSON string
slow_test_summary_instance = SlowTestSummary.from_json(json)
# print the JSON string representation of the object
print(SlowTestSummary.to_json())

# convert the object into a dict
slow_test_summary_dict = slow_test_summary_instance.to_dict()
# create an instance of SlowTestSummary from a dict
slow_test_summary_from_dict = SlowTestSummary.from_dict(slow_test_summary_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


