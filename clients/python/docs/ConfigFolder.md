# ConfigFolder


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**children** | **List[object]** | Nested folders (recursive). Schema uses Object to avoid OpenAPI recursion blow-up. | [optional] 
**name** | **str** |  | 

## Example

```python
from vulyk_client.models.config_folder import ConfigFolder

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigFolder from a JSON string
config_folder_instance = ConfigFolder.from_json(json)
# print the JSON string representation of the object
print(ConfigFolder.to_json())

# convert the object into a dict
config_folder_dict = config_folder_instance.to_dict()
# create an instance of ConfigFolder from a dict
config_folder_from_dict = ConfigFolder.from_dict(config_folder_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


