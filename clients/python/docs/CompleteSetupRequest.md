# CompleteSetupRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**base_url** | **str** |  | [optional] 
**default_locale** | **str** |  | [optional] 
**default_theme** | **str** |  | [optional] 
**default_timezone** | **str** |  | [optional] 
**display_name** | **str** |  | 
**email** | **str** |  | 
**instance_name** | **str** |  | [optional] 
**password** | **str** |  | 
**registration_mode** | [**RegistrationMode**](RegistrationMode.md) |  | [optional] 
**seed_sample** | **bool** | Seed sample projects: Kyiv concert + Vulyk QA (default true). | [optional] 
**setup_token** | **str** |  | 

## Example

```python
from vulyk_client.models.complete_setup_request import CompleteSetupRequest

# TODO update the JSON string below
json = "{}"
# create an instance of CompleteSetupRequest from a JSON string
complete_setup_request_instance = CompleteSetupRequest.from_json(json)
# print the JSON string representation of the object
print(CompleteSetupRequest.to_json())

# convert the object into a dict
complete_setup_request_dict = complete_setup_request_instance.to_dict()
# create an instance of CompleteSetupRequest from a dict
complete_setup_request_from_dict = CompleteSetupRequest.from_dict(complete_setup_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


