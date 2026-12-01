# CreateCiConfig


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config** | **object** |  | 
**enabled** | **bool** |  | [optional] 
**name** | **str** |  | 
**provider** | **str** | &#x60;github&#x60;, &#x60;gitlab&#x60;, &#x60;jenkins&#x60;, &#x60;forgejo&#x60;, &#x60;gitea&#x60;, &#x60;woodpecker&#x60;, &#x60;bitbucket&#x60;, or &#x60;other&#x60; | 
**webhook_secret** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.create_ci_config import CreateCiConfig

# TODO update the JSON string below
json = "{}"
# create an instance of CreateCiConfig from a JSON string
create_ci_config_instance = CreateCiConfig.from_json(json)
# print the JSON string representation of the object
print(CreateCiConfig.to_json())

# convert the object into a dict
create_ci_config_dict = create_ci_config_instance.to_dict()
# create an instance of CreateCiConfig from a dict
create_ci_config_from_dict = CreateCiConfig.from_dict(create_ci_config_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


