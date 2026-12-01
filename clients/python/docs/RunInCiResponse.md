# RunInCiResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_keys** | **List[str]** |  | 
**dispatch** | [**CiDispatch**](CiDispatch.md) |  | 
**run** | [**TestRun**](TestRun.md) |  | 

## Example

```python
from vulyk_client.models.run_in_ci_response import RunInCiResponse

# TODO update the JSON string below
json = "{}"
# create an instance of RunInCiResponse from a JSON string
run_in_ci_response_instance = RunInCiResponse.from_json(json)
# print the JSON string representation of the object
print(RunInCiResponse.to_json())

# convert the object into a dict
run_in_ci_response_dict = run_in_ci_response_instance.to_dict()
# create an instance of RunInCiResponse from a dict
run_in_ci_response_from_dict = RunInCiResponse.from_dict(run_in_ci_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


