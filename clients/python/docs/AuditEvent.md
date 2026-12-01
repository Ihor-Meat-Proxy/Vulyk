# AuditEvent

One row from `audit_events` (operator / security trail).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** |  | 
**actor_user_id** | **UUID** |  | [optional] 
**created_at** | **datetime** |  | 
**details** | **object** |  | 
**id** | **UUID** |  | 
**resource_id** | **str** |  | [optional] 
**resource_type** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.audit_event import AuditEvent

# TODO update the JSON string below
json = "{}"
# create an instance of AuditEvent from a JSON string
audit_event_instance = AuditEvent.from_json(json)
# print the JSON string representation of the object
print(AuditEvent.to_json())

# convert the object into a dict
audit_event_dict = audit_event_instance.to_dict()
# create an instance of AuditEvent from a dict
audit_event_from_dict = AuditEvent.from_dict(audit_event_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


