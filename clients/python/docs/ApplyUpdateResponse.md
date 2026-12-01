# ApplyUpdateResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**job** | [**UpdateJobPublic**](UpdateJobPublic.md) |  | 

## Example

```python
from vulyk_client.models.apply_update_response import ApplyUpdateResponse

# TODO update the JSON string below
json = "{}"
# create an instance of ApplyUpdateResponse from a JSON string
apply_update_response_instance = ApplyUpdateResponse.from_json(json)
# print the JSON string representation of the object
print(ApplyUpdateResponse.to_json())

# convert the object into a dict
apply_update_response_dict = apply_update_response_instance.to_dict()
# create an instance of ApplyUpdateResponse from a dict
apply_update_response_from_dict = ApplyUpdateResponse.from_dict(apply_update_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


