# ExportQuery


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**assignee** | **str** |  | [optional] 
**folder** | **str** |  | [optional] 
**format** | **str** | &#x60;csv&#x60; (default) or &#x60;pdf&#x60; | [optional] 
**priority** | **str** |  | [optional] 
**q** | **str** |  | [optional] 
**report** | **str** | &#x60;dashboard&#x60; (default), &#x60;coverage&#x60;, &#x60;trends&#x60;, &#x60;flaky&#x60;, &#x60;run&#x60;, &#x60;run_results&#x60; | [optional] 
**run_id** | **UUID** |  | [optional] 
**sort** | **str** |  | [optional] 
**status** | **str** | Filters for &#x60;report&#x3D;run_results&#x60; (same as RunResultsQuery). | [optional] 
**suite_id** | **UUID** |  | [optional] 

## Example

```python
from vulyk_client.models.export_query import ExportQuery

# TODO update the JSON string below
json = "{}"
# create an instance of ExportQuery from a JSON string
export_query_instance = ExportQuery.from_json(json)
# print the JSON string representation of the object
print(ExportQuery.to_json())

# convert the object into a dict
export_query_dict = export_query_instance.to_dict()
# create an instance of ExportQuery from a dict
export_query_from_dict = ExportQuery.from_dict(export_query_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


