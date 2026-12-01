# FlakyQuery


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**limit** | **int** |  | [optional] 
**lookback_runs** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.flaky_query import FlakyQuery

# TODO update the JSON string below
json = "{}"
# create an instance of FlakyQuery from a JSON string
flaky_query_instance = FlakyQuery.from_json(json)
# print the JSON string representation of the object
print(FlakyQuery.to_json())

# convert the object into a dict
flaky_query_dict = flaky_query_instance.to_dict()
# create an instance of FlakyQuery from a dict
flaky_query_from_dict = FlakyQuery.from_dict(flaky_query_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


