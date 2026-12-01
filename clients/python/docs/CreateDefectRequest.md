# CreateDefectRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | [optional] 
**description** | **str** |  | [optional] 
**integration_id** | **UUID** |  | 
**result_id** | **UUID** |  | [optional] 
**steps_to_reproduce** | **str** |  | [optional] 
**title** | **str** |  | 

## Example

```python
from vulyk_client.models.create_defect_request import CreateDefectRequest

# TODO update the JSON string below
json = "{}"
# create an instance of CreateDefectRequest from a JSON string
create_defect_request_instance = CreateDefectRequest.from_json(json)
# print the JSON string representation of the object
print(CreateDefectRequest.to_json())

# convert the object into a dict
create_defect_request_dict = create_defect_request_instance.to_dict()
# create an instance of CreateDefectRequest from a dict
create_defect_request_from_dict = CreateDefectRequest.from_dict(create_defect_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


