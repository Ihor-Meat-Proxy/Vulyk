# LinkDefectRequest

Record an existing remote issue without calling ALM create (#242).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | [optional] 
**external_key** | **str** |  | [optional] 
**external_url** | **str** |  | [optional] 
**integration_id** | **UUID** |  | [optional] 
**result_id** | **UUID** |  | [optional] 
**status** | **str** |  | [optional] 
**title** | **str** |  | 

## Example

```python
from vulyk_client.models.link_defect_request import LinkDefectRequest

# TODO update the JSON string below
json = "{}"
# create an instance of LinkDefectRequest from a JSON string
link_defect_request_instance = LinkDefectRequest.from_json(json)
# print the JSON string representation of the object
print(LinkDefectRequest.to_json())

# convert the object into a dict
link_defect_request_dict = link_defect_request_instance.to_dict()
# create an instance of LinkDefectRequest from a dict
link_defect_request_from_dict = LinkDefectRequest.from_dict(link_defect_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


