# ProviderKindInfo


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**default_base_url** | **str** |  | [optional] 
**id** | **str** |  | 
**name** | **str** |  | 
**requires_api_key** | **bool** |  | 

## Example

```python
from vulyk_client.models.provider_kind_info import ProviderKindInfo

# TODO update the JSON string below
json = "{}"
# create an instance of ProviderKindInfo from a JSON string
provider_kind_info_instance = ProviderKindInfo.from_json(json)
# print the JSON string representation of the object
print(ProviderKindInfo.to_json())

# convert the object into a dict
provider_kind_info_dict = provider_kind_info_instance.to_dict()
# create an instance of ProviderKindInfo from a dict
provider_kind_info_from_dict = ProviderKindInfo.from_dict(provider_kind_info_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


