# CreateIntegration


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**base_url** | **str** |  | [optional] 
**config** | **object** |  | [optional] 
**enabled** | **bool** |  | [optional] 
**kind** | **str** |  | 
**name** | **str** |  | 
**secrets** | **object** |  | [optional] 

## Example

```python
from vulyk_client.models.create_integration import CreateIntegration

# TODO update the JSON string below
json = "{}"
# create an instance of CreateIntegration from a JSON string
create_integration_instance = CreateIntegration.from_json(json)
# print the JSON string representation of the object
print(CreateIntegration.to_json())

# convert the object into a dict
create_integration_dict = create_integration_instance.to_dict()
# create an instance of CreateIntegration from a dict
create_integration_from_dict = CreateIntegration.from_dict(create_integration_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


