# UpdateConfiguration


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **str** |  | [optional] 
**name** | **str** |  | [optional] 
**position** | **int** |  | [optional] 
**variables** | **object** | When present, replaces the full variable map. | [optional] 

## Example

```python
from vulyk_client.models.update_configuration import UpdateConfiguration

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateConfiguration from a JSON string
update_configuration_instance = UpdateConfiguration.from_json(json)
# print the JSON string representation of the object
print(UpdateConfiguration.to_json())

# convert the object into a dict
update_configuration_dict = update_configuration_instance.to_dict()
# create an instance of UpdateConfiguration from a dict
update_configuration_from_dict = UpdateConfiguration.from_dict(update_configuration_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


