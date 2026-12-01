# ConfigProject


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_key_prefix** | **str** |  | [optional] 
**description** | **str** |  | 
**folders** | [**List[ConfigFolder]**](ConfigFolder.md) |  | [optional] 
**key** | **str** |  | 
**name** | **str** |  | 

## Example

```python
from vulyk_client.models.config_project import ConfigProject

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigProject from a JSON string
config_project_instance = ConfigProject.from_json(json)
# print the JSON string representation of the object
print(ConfigProject.to_json())

# convert the object into a dict
config_project_dict = config_project_instance.to_dict()
# create an instance of ConfigProject from a dict
config_project_from_dict = ConfigProject.from_dict(config_project_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


