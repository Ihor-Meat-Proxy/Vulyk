# CreateInviteRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**email** | **str** | Invitee email — must match the address used at registration. | 
**expires_in_days** | **int** | Days until expiry (default 7, max 365). | [optional] 
**role** | [**ProjectRole**](ProjectRole.md) | Intended project role when an admin later assigns membership (stored on the invite). | [optional] 

## Example

```python
from vulyk_client.models.create_invite_request import CreateInviteRequest

# TODO update the JSON string below
json = "{}"
# create an instance of CreateInviteRequest from a JSON string
create_invite_request_instance = CreateInviteRequest.from_json(json)
# print the JSON string representation of the object
print(CreateInviteRequest.to_json())

# convert the object into a dict
create_invite_request_dict = create_invite_request_instance.to_dict()
# create an instance of CreateInviteRequest from a dict
create_invite_request_from_dict = CreateInviteRequest.from_dict(create_invite_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


