# ListDefectsQuery


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | [optional] 
**integration_id** | **UUID** |  | [optional] 
**limit** | **int** |  | [optional] 
**offset** | **int** |  | [optional] 
**q** | **str** |  | [optional] 
**result_id** | **UUID** |  | [optional] 
**status** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.list_defects_query import ListDefectsQuery

# TODO update the JSON string below
json = "{}"
# create an instance of ListDefectsQuery from a JSON string
list_defects_query_instance = ListDefectsQuery.from_json(json)
# print the JSON string representation of the object
print(ListDefectsQuery.to_json())

# convert the object into a dict
list_defects_query_dict = list_defects_query_instance.to_dict()
# create an instance of ListDefectsQuery from a dict
list_defects_query_from_dict = ListDefectsQuery.from_dict(list_defects_query_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


