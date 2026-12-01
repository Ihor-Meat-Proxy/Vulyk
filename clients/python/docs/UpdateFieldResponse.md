# UpdateFieldResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**var_field** | [**CustomFieldDefinitionDetail**](CustomFieldDefinitionDetail.md) |  | 
**warning** | [**ScopeChangeWarning**](ScopeChangeWarning.md) |  | [optional] 

## Example

```python
from vulyk_client.models.update_field_response import UpdateFieldResponse

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateFieldResponse from a JSON string
update_field_response_instance = UpdateFieldResponse.from_json(json)
# print the JSON string representation of the object
print(UpdateFieldResponse.to_json())

# convert the object into a dict
update_field_response_dict = update_field_response_instance.to_dict()
# create an instance of UpdateFieldResponse from a dict
update_field_response_from_dict = UpdateFieldResponse.from_dict(update_field_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


