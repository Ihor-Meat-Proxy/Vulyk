# RoleMatrixResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**roles** | [**List[RoleMatrixRow]**](RoleMatrixRow.md) |  | 

## Example

```python
from vulyk_client.models.role_matrix_response import RoleMatrixResponse

# TODO update the JSON string below
json = "{}"
# create an instance of RoleMatrixResponse from a JSON string
role_matrix_response_instance = RoleMatrixResponse.from_json(json)
# print the JSON string representation of the object
print(RoleMatrixResponse.to_json())

# convert the object into a dict
role_matrix_response_dict = role_matrix_response_instance.to_dict()
# create an instance of RoleMatrixResponse from a dict
role_matrix_response_from_dict = RoleMatrixResponse.from_dict(role_matrix_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


