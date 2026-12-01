# CreateConfigurationGroup


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **str** |  | [optional] 
**name** | **str** |  | 
**position** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.create_configuration_group import CreateConfigurationGroup

# TODO update the JSON string below
json = "{}"
# create an instance of CreateConfigurationGroup from a JSON string
create_configuration_group_instance = CreateConfigurationGroup.from_json(json)
# print the JSON string representation of the object
print(CreateConfigurationGroup.to_json())

# convert the object into a dict
create_configuration_group_dict = create_configuration_group_instance.to_dict()
# create an instance of CreateConfigurationGroup from a dict
create_configuration_group_from_dict = CreateConfigurationGroup.from_dict(create_configuration_group_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


