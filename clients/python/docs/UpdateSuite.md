# UpdateSuite


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**clear_parent** | **bool** | When true, move folder to project root (parent_id &#x3D; NULL). | [optional] 
**name** | **str** |  | [optional] 
**parent_id** | **UUID** |  | [optional] 
**sort_order** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.update_suite import UpdateSuite

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateSuite from a JSON string
update_suite_instance = UpdateSuite.from_json(json)
# print the JSON string representation of the object
print(UpdateSuite.to_json())

# convert the object into a dict
update_suite_dict = update_suite_instance.to_dict()
# create an instance of UpdateSuite from a dict
update_suite_from_dict = UpdateSuite.from_dict(update_suite_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


