# LegacyErrorDetail

Nested error object retained for backward compatibility with clients that parse `{ \"error\": { \"code\", \"message\" } }`.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**code** | **str** |  | 
**message** | **str** |  | 
**reset_at** | **datetime** |  | [optional] 

## Example

```python
from vulyk_client.models.legacy_error_detail import LegacyErrorDetail

# TODO update the JSON string below
json = "{}"
# create an instance of LegacyErrorDetail from a JSON string
legacy_error_detail_instance = LegacyErrorDetail.from_json(json)
# print the JSON string representation of the object
print(LegacyErrorDetail.to_json())

# convert the object into a dict
legacy_error_detail_dict = legacy_error_detail_instance.to_dict()
# create an instance of LegacyErrorDetail from a dict
legacy_error_detail_from_dict = LegacyErrorDetail.from_dict(legacy_error_detail_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


