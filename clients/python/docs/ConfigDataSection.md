# ConfigDataSection


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cases** | **List[object]** |  | [optional] 
**requirements** | **List[object]** |  | [optional] 
**runs** | **List[object]** |  | [optional] 

## Example

```python
from vulyk_client.models.config_data_section import ConfigDataSection

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigDataSection from a JSON string
config_data_section_instance = ConfigDataSection.from_json(json)
# print the JSON string representation of the object
print(ConfigDataSection.to_json())

# convert the object into a dict
config_data_section_dict = config_data_section_instance.to_dict()
# create an instance of ConfigDataSection from a dict
config_data_section_from_dict = ConfigDataSection.from_dict(config_data_section_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


