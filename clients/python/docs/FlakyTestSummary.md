# FlakyTestSummary


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | 
**case_key** | **str** |  | 
**case_title** | **str** |  | 
**flips** | **int** |  | 
**latest_status** | **str** |  | 
**statuses** | **List[str]** |  | 

## Example

```python
from vulyk_client.models.flaky_test_summary import FlakyTestSummary

# TODO update the JSON string below
json = "{}"
# create an instance of FlakyTestSummary from a JSON string
flaky_test_summary_instance = FlakyTestSummary.from_json(json)
# print the JSON string representation of the object
print(FlakyTestSummary.to_json())

# convert the object into a dict
flaky_test_summary_dict = flaky_test_summary_instance.to_dict()
# create an instance of FlakyTestSummary from a dict
flaky_test_summary_from_dict = FlakyTestSummary.from_dict(flaky_test_summary_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


