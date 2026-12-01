# FlakyCase


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | 
**case_key** | **str** |  | 
**failures** | **int** |  | 
**flake_score** | **float** |  | 
**last_statuses** | **List[str]** |  | 
**passes** | **int** |  | 
**runs_seen** | **int** |  | 
**title** | **str** |  | 

## Example

```python
from vulyk_client.models.flaky_case import FlakyCase

# TODO update the JSON string below
json = "{}"
# create an instance of FlakyCase from a JSON string
flaky_case_instance = FlakyCase.from_json(json)
# print the JSON string representation of the object
print(FlakyCase.to_json())

# convert the object into a dict
flaky_case_dict = flaky_case_instance.to_dict()
# create an instance of FlakyCase from a dict
flaky_case_from_dict = FlakyCase.from_dict(flaky_case_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


