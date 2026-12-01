# PageAuditEventItemsInner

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
from vulyk_client.models.page_audit_event_items_inner import PageAuditEventItemsInner

# TODO update the JSON string below
json = "{}"
# create an instance of PageAuditEventItemsInner from a JSON string
page_audit_event_items_inner_instance = PageAuditEventItemsInner.from_json(json)
# print the JSON string representation of the object
print(PageAuditEventItemsInner.to_json())

# convert the object into a dict
page_audit_event_items_inner_dict = page_audit_event_items_inner_instance.to_dict()
# create an instance of PageAuditEventItemsInner from a dict
page_audit_event_items_inner_from_dict = PageAuditEventItemsInner.from_dict(page_audit_event_items_inner_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


