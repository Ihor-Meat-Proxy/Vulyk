# TrendsQuery


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**granularity** | **str** | &#x60;run&#x60; (default) or &#x60;day&#x60; | [optional] 
**limit** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.trends_query import TrendsQuery

# TODO update the JSON string below
json = "{}"
# create an instance of TrendsQuery from a JSON string
trends_query_instance = TrendsQuery.from_json(json)
# print the JSON string representation of the object
print(TrendsQuery.to_json())

# convert the object into a dict
trends_query_dict = trends_query_instance.to_dict()
# create an instance of TrendsQuery from a dict
trends_query_from_dict = TrendsQuery.from_dict(trends_query_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


