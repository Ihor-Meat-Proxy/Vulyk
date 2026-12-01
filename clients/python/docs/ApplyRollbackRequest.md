# ApplyRollbackRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**confirm** | **str** | Must be the literal string &#x60;ROLLBACK&#x60;. | 
**version** | **str** | Optional explicit target version; defaults to the active rollback point. | [optional] 

## Example

```python
from vulyk_client.models.apply_rollback_request import ApplyRollbackRequest

# TODO update the JSON string below
json = "{}"
# create an instance of ApplyRollbackRequest from a JSON string
apply_rollback_request_instance = ApplyRollbackRequest.from_json(json)
# print the JSON string representation of the object
print(ApplyRollbackRequest.to_json())

# convert the object into a dict
apply_rollback_request_dict = apply_rollback_request_instance.to_dict()
# create an instance of ApplyRollbackRequest from a dict
apply_rollback_request_from_dict = ApplyRollbackRequest.from_dict(apply_rollback_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


