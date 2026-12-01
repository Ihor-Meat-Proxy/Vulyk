# CreateSharedStepLine


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** |  | [optional] 
**data** | **str** |  | [optional] 
**expected_result** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.create_shared_step_line import CreateSharedStepLine

# TODO update the JSON string below
json = "{}"
# create an instance of CreateSharedStepLine from a JSON string
create_shared_step_line_instance = CreateSharedStepLine.from_json(json)
# print the JSON string representation of the object
print(CreateSharedStepLine.to_json())

# convert the object into a dict
create_shared_step_line_dict = create_shared_step_line_instance.to_dict()
# create an instance of CreateSharedStepLine from a dict
create_shared_step_line_from_dict = CreateSharedStepLine.from_dict(create_shared_step_line_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


