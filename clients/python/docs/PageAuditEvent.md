# PageAuditEvent


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**items** | [**List[PageAuditEventItemsInner]**](PageAuditEventItemsInner.md) |  | 
**limit** | **int** |  | 
**offset** | **int** |  | 
**total** | **int** |  | 

## Example

```python
from vulyk_client.models.page_audit_event import PageAuditEvent

# TODO update the JSON string below
json = "{}"
# create an instance of PageAuditEvent from a JSON string
page_audit_event_instance = PageAuditEvent.from_json(json)
# print the JSON string representation of the object
print(PageAuditEvent.to_json())

# convert the object into a dict
page_audit_event_dict = page_audit_event_instance.to_dict()
# create an instance of PageAuditEvent from a dict
page_audit_event_from_dict = PageAuditEvent.from_dict(page_audit_event_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


