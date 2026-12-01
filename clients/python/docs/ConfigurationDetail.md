# ConfigurationDetail


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **str** |  | 
**group_id** | **UUID** |  | 
**id** | **UUID** |  | 
**name** | **str** |  | 
**position** | **int** |  | 
**variables** | **object** | Variable key → value for this configuration. | 

## Example

```python
from vulyk_client.models.configuration_detail import ConfigurationDetail

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigurationDetail from a JSON string
configuration_detail_instance = ConfigurationDetail.from_json(json)
# print the JSON string representation of the object
print(ConfigurationDetail.to_json())

# convert the object into a dict
configuration_detail_dict = configuration_detail_instance.to_dict()
# create an instance of ConfigurationDetail from a dict
configuration_detail_from_dict = ConfigurationDetail.from_dict(configuration_detail_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


