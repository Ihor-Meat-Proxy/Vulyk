# UpdateCiConfig


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config** | **object** |  | 
**enabled** | **bool** |  | [optional] 
**name** | **str** |  | [optional] 
**webhook_secret** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_ci_config import UpdateCiConfig

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateCiConfig from a JSON string
update_ci_config_instance = UpdateCiConfig.from_json(json)
# print the JSON string representation of the object
print(UpdateCiConfig.to_json())

# convert the object into a dict
update_ci_config_dict = update_ci_config_instance.to_dict()
# create an instance of UpdateCiConfig from a dict
update_ci_config_from_dict = UpdateCiConfig.from_dict(update_ci_config_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


