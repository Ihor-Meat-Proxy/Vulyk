# CreateInviteResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**invite** | [**InvitePublic**](InvitePublic.md) |  | 
**token** | **str** | Plaintext invite token — shown once; share out-of-band with the invitee. | 

## Example

```python
from vulyk_client.models.create_invite_response import CreateInviteResponse

# TODO update the JSON string below
json = "{}"
# create an instance of CreateInviteResponse from a JSON string
create_invite_response_instance = CreateInviteResponse.from_json(json)
# print the JSON string representation of the object
print(CreateInviteResponse.to_json())

# convert the object into a dict
create_invite_response_dict = create_invite_response_instance.to_dict()
# create an instance of CreateInviteResponse from a dict
create_invite_response_from_dict = CreateInviteResponse.from_dict(create_invite_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


