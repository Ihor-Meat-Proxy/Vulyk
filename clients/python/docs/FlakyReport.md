# FlakyReport


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cases** | [**List[FlakyCase]**](FlakyCase.md) |  | 
**lookback_runs** | **int** |  | 
**project_id** | **UUID** |  | 

## Example

```python
from vulyk_client.models.flaky_report import FlakyReport

# TODO update the JSON string below
json = "{}"
# create an instance of FlakyReport from a JSON string
flaky_report_instance = FlakyReport.from_json(json)
# print the JSON string representation of the object
print(FlakyReport.to_json())

# convert the object into a dict
flaky_report_dict = flaky_report_instance.to_dict()
# create an instance of FlakyReport from a dict
flaky_report_from_dict = FlakyReport.from_dict(flaky_report_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


