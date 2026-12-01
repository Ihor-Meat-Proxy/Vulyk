# UpdateConfigurationGroup


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **str** |  | [optional] 
**name** | **str** |  | [optional] 
**position** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.update_configuration_group import UpdateConfigurationGroup

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateConfigurationGroup from a JSON string
update_configuration_group_instance = UpdateConfigurationGroup.from_json(json)
# print the JSON string representation of the object
print(UpdateConfigurationGroup.to_json())

# convert the object into a dict
update_configuration_group_dict = update_configuration_group_instance.to_dict()
# create an instance of UpdateConfigurationGroup from a dict
update_configuration_group_from_dict = UpdateConfigurationGroup.from_dict(update_configuration_group_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


