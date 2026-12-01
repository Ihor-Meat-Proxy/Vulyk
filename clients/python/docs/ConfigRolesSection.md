# ConfigRolesSection


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**memberships** | [**List[ConfigMembership]**](ConfigMembership.md) |  | [optional] 

## Example

```python
from vulyk_client.models.config_roles_section import ConfigRolesSection

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigRolesSection from a JSON string
config_roles_section_instance = ConfigRolesSection.from_json(json)
# print the JSON string representation of the object
print(ConfigRolesSection.to_json())

# convert the object into a dict
config_roles_section_dict = config_roles_section_instance.to_dict()
# create an instance of ConfigRolesSection from a dict
config_roles_section_from_dict = ConfigRolesSection.from_dict(config_roles_section_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


