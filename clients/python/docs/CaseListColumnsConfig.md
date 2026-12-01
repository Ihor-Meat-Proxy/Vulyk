# CaseListColumnsConfig


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**columns** | [**List[CaseListColumnPref]**](CaseListColumnPref.md) |  | 
**order** | **str** | &#x60;asc&#x60; | &#x60;desc&#x60; | [optional] 
**sort** | **str** | Optional persisted sort field (&#x60;key&#x60;, &#x60;title&#x60;, &#x60;cf:&lt;uuid&gt;&#x60;, …). | [optional] 

## Example

```python
from vulyk_client.models.case_list_columns_config import CaseListColumnsConfig

# TODO update the JSON string below
json = "{}"
# create an instance of CaseListColumnsConfig from a JSON string
case_list_columns_config_instance = CaseListColumnsConfig.from_json(json)
# print the JSON string representation of the object
print(CaseListColumnsConfig.to_json())

# convert the object into a dict
case_list_columns_config_dict = case_list_columns_config_instance.to_dict()
# create an instance of CaseListColumnsConfig from a dict
case_list_columns_config_from_dict = CaseListColumnsConfig.from_dict(case_list_columns_config_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


