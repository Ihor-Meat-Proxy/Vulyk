# CreateSharedStep


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **str** |  | [optional] 
**lines** | [**List[CreateSharedStepLine]**](CreateSharedStepLine.md) |  | [optional] 
**name** | **str** |  | 

## Example

```python
from vulyk_client.models.create_shared_step import CreateSharedStep

# TODO update the JSON string below
json = "{}"
# create an instance of CreateSharedStep from a JSON string
create_shared_step_instance = CreateSharedStep.from_json(json)
# print the JSON string representation of the object
print(CreateSharedStep.to_json())

# convert the object into a dict
create_shared_step_dict = create_shared_step_instance.to_dict()
# create an instance of CreateSharedStep from a dict
create_shared_step_from_dict = CreateSharedStep.from_dict(create_shared_step_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


