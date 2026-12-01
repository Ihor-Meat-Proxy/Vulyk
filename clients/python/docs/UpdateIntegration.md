# UpdateIntegration


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**base_url** | **str** |  | [optional] 
**config** | **object** |  | [optional] 
**enabled** | **bool** |  | [optional] 
**name** | **str** |  | [optional] 
**secrets** | **object** |  | [optional] 

## Example

```python
from vulyk_client.models.update_integration import UpdateIntegration

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateIntegration from a JSON string
update_integration_instance = UpdateIntegration.from_json(json)
# print the JSON string representation of the object
print(UpdateIntegration.to_json())

# convert the object into a dict
update_integration_dict = update_integration_instance.to_dict()
# create an instance of UpdateIntegration from a dict
update_integration_from_dict = UpdateIntegration.from_dict(update_integration_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


