# CiConfig


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config** | **object** |  | 
**created_at** | **datetime** |  | 
**enabled** | **bool** |  | 
**id** | **UUID** |  | 
**name** | **str** |  | 
**project_id** | **UUID** |  | 
**provider** | **str** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.ci_config import CiConfig

# TODO update the JSON string below
json = "{}"
# create an instance of CiConfig from a JSON string
ci_config_instance = CiConfig.from_json(json)
# print the JSON string representation of the object
print(CiConfig.to_json())

# convert the object into a dict
ci_config_dict = ci_config_instance.to_dict()
# create an instance of CiConfig from a dict
ci_config_from_dict = CiConfig.from_dict(ci_config_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


