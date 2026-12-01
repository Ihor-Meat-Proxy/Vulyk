# ConfigurationGroupDetail


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **str** |  | 
**id** | **UUID** |  | 
**name** | **str** |  | 
**position** | **int** |  | 
**project_id** | **UUID** |  | 
**configurations** | [**List[ConfigurationDetail]**](ConfigurationDetail.md) |  | 

## Example

```python
from vulyk_client.models.configuration_group_detail import ConfigurationGroupDetail

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigurationGroupDetail from a JSON string
configuration_group_detail_instance = ConfigurationGroupDetail.from_json(json)
# print the JSON string representation of the object
print(ConfigurationGroupDetail.to_json())

# convert the object into a dict
configuration_group_detail_dict = configuration_group_detail_instance.to_dict()
# create an instance of ConfigurationGroupDetail from a dict
configuration_group_detail_from_dict = ConfigurationGroupDetail.from_dict(configuration_group_detail_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


