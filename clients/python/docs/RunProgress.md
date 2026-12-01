# RunProgress


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**blocked** | **int** |  | 
**completed** | **int** |  | 
**failed** | **int** |  | 
**passed** | **int** |  | 
**percent** | **float** |  | 
**retest** | **int** |  | 
**skipped** | **int** |  | 
**total** | **int** |  | 
**untested** | **int** |  | 

## Example

```python
from vulyk_client.models.run_progress import RunProgress

# TODO update the JSON string below
json = "{}"
# create an instance of RunProgress from a JSON string
run_progress_instance = RunProgress.from_json(json)
# print the JSON string representation of the object
print(RunProgress.to_json())

# convert the object into a dict
run_progress_dict = run_progress_instance.to_dict()
# create an instance of RunProgress from a dict
run_progress_from_dict = RunProgress.from_dict(run_progress_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


