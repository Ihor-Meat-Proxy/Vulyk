# InvitePublic

Public invite row (token never included).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**accepted_at** | **datetime** |  | [optional] 
**created_at** | **datetime** |  | 
**email** | **str** |  | 
**expires_at** | **datetime** |  | 
**id** | **UUID** |  | 
**invited_by** | **UUID** |  | [optional] 
**role** | [**ProjectRole**](ProjectRole.md) |  | 

## Example

```python
from vulyk_client.models.invite_public import InvitePublic

# TODO update the JSON string below
json = "{}"
# create an instance of InvitePublic from a JSON string
invite_public_instance = InvitePublic.from_json(json)
# print the JSON string representation of the object
print(InvitePublic.to_json())

# convert the object into a dict
invite_public_dict = invite_public_instance.to_dict()
# create an instance of InvitePublic from a dict
invite_public_from_dict = InvitePublic.from_dict(invite_public_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


