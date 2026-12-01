# MembershipView


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **datetime** |  | 
**display_name** | **str** |  | 
**email** | **str** |  | 
**id** | **UUID** |  | 
**project_id** | **UUID** |  | 
**role** | [**ProjectRole**](ProjectRole.md) |  | 
**updated_at** | **datetime** |  | 
**user_id** | **UUID** |  | 

## Example

```python
from vulyk_client.models.membership_view import MembershipView

# TODO update the JSON string below
json = "{}"
# create an instance of MembershipView from a JSON string
membership_view_instance = MembershipView.from_json(json)
# print the JSON string representation of the object
print(MembershipView.to_json())

# convert the object into a dict
membership_view_dict = membership_view_instance.to_dict()
# create an instance of MembershipView from a dict
membership_view_from_dict = MembershipView.from_dict(membership_view_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


