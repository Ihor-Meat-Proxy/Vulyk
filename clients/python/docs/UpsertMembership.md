# UpsertMembership


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**role** | [**ProjectRole**](ProjectRole.md) |  | 
**user_id** | **UUID** |  | 

## Example

```python
from vulyk_client.models.upsert_membership import UpsertMembership

# TODO update the JSON string below
json = "{}"
# create an instance of UpsertMembership from a JSON string
upsert_membership_instance = UpsertMembership.from_json(json)
# print the JSON string representation of the object
print(UpsertMembership.to_json())

# convert the object into a dict
upsert_membership_dict = upsert_membership_instance.to_dict()
# create an instance of UpsertMembership from a dict
upsert_membership_from_dict = UpsertMembership.from_dict(upsert_membership_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


