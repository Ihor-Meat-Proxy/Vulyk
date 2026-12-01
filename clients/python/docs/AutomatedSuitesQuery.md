# AutomatedSuitesQuery


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_by** | **str** |  | [optional] 
**limit** | **int** |  | [optional] 
**offset** | **int** |  | [optional] 
**q** | **str** |  | [optional] 
**sort** | **str** |  | [optional] 
**status** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.automated_suites_query import AutomatedSuitesQuery

# TODO update the JSON string below
json = "{}"
# create an instance of AutomatedSuitesQuery from a JSON string
automated_suites_query_instance = AutomatedSuitesQuery.from_json(json)
# print the JSON string representation of the object
print(AutomatedSuitesQuery.to_json())

# convert the object into a dict
automated_suites_query_dict = automated_suites_query_instance.to_dict()
# create an instance of AutomatedSuitesQuery from a dict
automated_suites_query_from_dict = AutomatedSuitesQuery.from_dict(automated_suites_query_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


