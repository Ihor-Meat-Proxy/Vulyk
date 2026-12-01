# CreateSuite


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **str** |  | 
**parent_id** | **UUID** |  | [optional] 
**sort_order** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.create_suite import CreateSuite

# TODO update the JSON string below
json = "{}"
# create an instance of CreateSuite from a JSON string
create_suite_instance = CreateSuite.from_json(json)
# print the JSON string representation of the object
print(CreateSuite.to_json())

# convert the object into a dict
create_suite_dict = create_suite_instance.to_dict()
# create an instance of CreateSuite from a dict
create_suite_from_dict = CreateSuite.from_dict(create_suite_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


