# Suite


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_count** | **int** | Recursive total: this folder + all descendant folders. | [optional] 
**created_at** | **datetime** |  | 
**direct_case_count** | **int** | Cases whose &#x60;suite_id&#x60; is exactly this folder (no descendants). | [optional] 
**id** | **UUID** |  | 
**name** | **str** |  | 
**parent_id** | **UUID** |  | [optional] 
**project_id** | **UUID** |  | 
**sort_order** | **int** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.suite import Suite

# TODO update the JSON string below
json = "{}"
# create an instance of Suite from a JSON string
suite_instance = Suite.from_json(json)
# print the JSON string representation of the object
print(Suite.to_json())

# convert the object into a dict
suite_dict = suite_instance.to_dict()
# create an instance of Suite from a dict
suite_from_dict = Suite.from_dict(suite_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


