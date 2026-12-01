# RunConfigurationView


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **UUID** |  | 
**label** | **str** |  | 
**run_id** | **UUID** |  | 
**values** | **object** | Merged key→value snapshot at create-run (later groups override same keys). | 
**configuration_ids** | **List[UUID]** | Library configuration ids that form this matrix cell. | 

## Example

```python
from vulyk_client.models.run_configuration_view import RunConfigurationView

# TODO update the JSON string below
json = "{}"
# create an instance of RunConfigurationView from a JSON string
run_configuration_view_instance = RunConfigurationView.from_json(json)
# print the JSON string representation of the object
print(RunConfigurationView.to_json())

# convert the object into a dict
run_configuration_view_dict = run_configuration_view_instance.to_dict()
# create an instance of RunConfigurationView from a dict
run_configuration_view_from_dict = RunConfigurationView.from_dict(run_configuration_view_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


