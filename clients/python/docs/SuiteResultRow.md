# SuiteResultRow


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**attachment_count** | **int** |  | 
**case_id** | **UUID** |  | [optional] 
**case_key** | **str** |  | [optional] 
**case_title** | **str** |  | [optional] 
**dataset** | **str** |  | [optional] 
**duration_ms** | **int** |  | [optional] 
**environment** | **str** |  | [optional] 
**environment_vars** | **object** |  | 
**executed_at** | **datetime** |  | 
**external_id** | **str** |  | [optional] 
**message** | **str** |  | 
**result_id** | **UUID** |  | 
**status** | **str** |  | 

## Example

```python
from vulyk_client.models.suite_result_row import SuiteResultRow

# TODO update the JSON string below
json = "{}"
# create an instance of SuiteResultRow from a JSON string
suite_result_row_instance = SuiteResultRow.from_json(json)
# print the JSON string representation of the object
print(SuiteResultRow.to_json())

# convert the object into a dict
suite_result_row_dict = suite_result_row_instance.to_dict()
# create an instance of SuiteResultRow from a dict
suite_result_row_from_dict = SuiteResultRow.from_dict(suite_result_row_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


