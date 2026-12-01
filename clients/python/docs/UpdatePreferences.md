# UpdatePreferences


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**density** | **str** |  | [optional] 
**font_family** | **str** |  | [optional] 
**font_size** | **int** |  | [optional] 
**notify_email** | **bool** |  | [optional] 
**notify_in_app** | **bool** |  | [optional] 
**notify_run_updates** | **bool** |  | [optional] 
**reduced_motion** | **bool** | Pass &#x60;null&#x60; explicitly to clear override and follow system again. | [optional] 
**theme** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_preferences import UpdatePreferences

# TODO update the JSON string below
json = "{}"
# create an instance of UpdatePreferences from a JSON string
update_preferences_instance = UpdatePreferences.from_json(json)
# print the JSON string representation of the object
print(UpdatePreferences.to_json())

# convert the object into a dict
update_preferences_dict = update_preferences_instance.to_dict()
# create an instance of UpdatePreferences from a dict
update_preferences_from_dict = UpdatePreferences.from_dict(update_preferences_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


