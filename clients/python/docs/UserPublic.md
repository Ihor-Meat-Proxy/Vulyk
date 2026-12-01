# UserPublic


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **datetime** |  | 
**disabled_at** | **datetime** |  | [optional] 
**display_name** | **str** |  | 
**email** | **str** |  | 
**id** | **UUID** |  | 
**is_system_admin** | **bool** |  | 
**locale** | **str** |  | [optional] 
**must_change_password** | **bool** |  | 
**preferences** | [**UserPreferences**](UserPreferences.md) |  | 
**timezone** | **str** |  | [optional] 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.user_public import UserPublic

# TODO update the JSON string below
json = "{}"
# create an instance of UserPublic from a JSON string
user_public_instance = UserPublic.from_json(json)
# print the JSON string representation of the object
print(UserPublic.to_json())

# convert the object into a dict
user_public_dict = user_public_instance.to_dict()
# create an instance of UserPublic from a dict
user_public_from_dict = UserPublic.from_dict(user_public_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


