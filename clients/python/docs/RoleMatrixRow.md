# RoleMatrixRow

Static matrix rows for docs / OpenAPI / admin UI.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**display_name** | **str** |  | 
**permissions** | **List[str]** |  | 
**role** | [**ProjectRole**](ProjectRole.md) |  | 

## Example

```python
from vulyk_client.models.role_matrix_row import RoleMatrixRow

# TODO update the JSON string below
json = "{}"
# create an instance of RoleMatrixRow from a JSON string
role_matrix_row_instance = RoleMatrixRow.from_json(json)
# print the JSON string representation of the object
print(RoleMatrixRow.to_json())

# convert the object into a dict
role_matrix_row_dict = role_matrix_row_instance.to_dict()
# create an instance of RoleMatrixRow from a dict
role_matrix_row_from_dict = RoleMatrixRow.from_dict(role_matrix_row_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


