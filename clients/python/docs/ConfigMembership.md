# ConfigMembership


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**email** | **str** |  | 
**project_key** | **str** |  | 
**role** | **str** |  | 

## Example

```python
from vulyk_client.models.config_membership import ConfigMembership

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigMembership from a JSON string
config_membership_instance = ConfigMembership.from_json(json)
# print the JSON string representation of the object
print(ConfigMembership.to_json())

# convert the object into a dict
config_membership_dict = config_membership_instance.to_dict()
# create an instance of ConfigMembership from a dict
config_membership_from_dict = ConfigMembership.from_dict(config_membership_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


