# UpdateMeRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**display_name** | **str** |  | [optional] 
**locale** | **str** | UI locale: &#x60;en&#x60;, &#x60;uk&#x60;, &#x60;fr&#x60;, &#x60;es&#x60;, or &#x60;de&#x60;. | [optional] 
**preferences** | [**UpdatePreferences**](UpdatePreferences.md) |  | [optional] 
**timezone** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_me_request import UpdateMeRequest

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateMeRequest from a JSON string
update_me_request_instance = UpdateMeRequest.from_json(json)
# print the JSON string representation of the object
print(UpdateMeRequest.to_json())

# convert the object into a dict
update_me_request_dict = update_me_request_instance.to_dict()
# create an instance of UpdateMeRequest from a dict
update_me_request_from_dict = UpdateMeRequest.from_dict(update_me_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


