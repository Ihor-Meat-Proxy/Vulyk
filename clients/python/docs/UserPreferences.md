# UserPreferences


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**density** | **str** | &#x60;compact&#x60; | &#x60;comfortable&#x60; | [optional] 
**font_family** | **str** | UI body font family id (&#x60;inter&#x60; default). See &#x60;FONT_FAMILIES&#x60;. | [optional] 
**font_size** | **int** | Base font scale percent (87–138). | [optional] 
**notify_email** | **bool** | Email notification preference. | [optional] 
**notify_in_app** | **bool** | In-app notification preference. | [optional] 
**notify_run_updates** | **bool** | Notify on test-run status updates. | [optional] 
**reduced_motion** | **bool** | &#x60;None&#x60; &#x3D; follow &#x60;prefers-reduced-motion&#x60;; &#x60;Some(true/false)&#x60; overrides. | [optional] 
**theme** | **str** | &#x60;system&#x60; | &#x60;light&#x60; | &#x60;dark&#x60; | &#x60;high_contrast&#x60; | &#x60;sepia&#x60; | [optional] 

## Example

```python
from vulyk_client.models.user_preferences import UserPreferences

# TODO update the JSON string below
json = "{}"
# create an instance of UserPreferences from a JSON string
user_preferences_instance = UserPreferences.from_json(json)
# print the JSON string representation of the object
print(UserPreferences.to_json())

# convert the object into a dict
user_preferences_dict = user_preferences_instance.to_dict()
# create an instance of UserPreferences from a dict
user_preferences_from_dict = UserPreferences.from_dict(user_preferences_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


