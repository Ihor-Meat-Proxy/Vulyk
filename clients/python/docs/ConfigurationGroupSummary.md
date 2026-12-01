# ConfigurationGroupSummary


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **str** |  | 
**id** | **UUID** |  | 
**name** | **str** |  | 
**position** | **int** |  | 
**project_id** | **UUID** |  | 
**configuration_count** | **int** |  | 

## Example

```python
from vulyk_client.models.configuration_group_summary import ConfigurationGroupSummary

# TODO update the JSON string below
json = "{}"
# create an instance of ConfigurationGroupSummary from a JSON string
configuration_group_summary_instance = ConfigurationGroupSummary.from_json(json)
# print the JSON string representation of the object
print(ConfigurationGroupSummary.to_json())

# convert the object into a dict
configuration_group_summary_dict = configuration_group_summary_instance.to_dict()
# create an instance of ConfigurationGroupSummary from a dict
configuration_group_summary_from_dict = ConfigurationGroupSummary.from_dict(configuration_group_summary_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


