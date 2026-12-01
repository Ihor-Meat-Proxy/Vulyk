# UpdateDefectRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**metadata** | **object** |  | 
**status** | **str** |  | [optional] 
**title** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.update_defect_request import UpdateDefectRequest

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateDefectRequest from a JSON string
update_defect_request_instance = UpdateDefectRequest.from_json(json)
# print the JSON string representation of the object
print(UpdateDefectRequest.to_json())

# convert the object into a dict
update_defect_request_dict = update_defect_request_instance.to_dict()
# create an instance of UpdateDefectRequest from a dict
update_defect_request_from_dict = UpdateDefectRequest.from_dict(update_defect_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


