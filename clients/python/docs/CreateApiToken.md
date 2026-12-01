# CreateApiToken


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **str** |  | 
**permissions** | **List[str]** | Non-empty subset of project permission strings. | 
**project_id** | **UUID** | Project the token may access. | 

## Example

```python
from vulyk_client.models.create_api_token import CreateApiToken

# TODO update the JSON string below
json = "{}"
# create an instance of CreateApiToken from a JSON string
create_api_token_instance = CreateApiToken.from_json(json)
# print the JSON string representation of the object
print(CreateApiToken.to_json())

# convert the object into a dict
create_api_token_dict = create_api_token_instance.to_dict()
# create an instance of CreateApiToken from a dict
create_api_token_from_dict = CreateApiToken.from_dict(create_api_token_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


