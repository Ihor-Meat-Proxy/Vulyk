# DeleteSuiteQuery

Options when deleting a non-empty folder.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**on_nonempty** | **str** | &#x60;move_to_parent&#x60; (default) reparents cases/children to the deleted folder&#39;s parent. &#x60;delete_cases&#x60; deletes cases in this folder (and descendants) and retires their keys. | [optional] 

## Example

```python
from vulyk_client.models.delete_suite_query import DeleteSuiteQuery

# TODO update the JSON string below
json = "{}"
# create an instance of DeleteSuiteQuery from a JSON string
delete_suite_query_instance = DeleteSuiteQuery.from_json(json)
# print the JSON string representation of the object
print(DeleteSuiteQuery.to_json())

# convert the object into a dict
delete_suite_query_dict = delete_suite_query_instance.to_dict()
# create an instance of DeleteSuiteQuery from a dict
delete_suite_query_from_dict = DeleteSuiteQuery.from_dict(delete_suite_query_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


