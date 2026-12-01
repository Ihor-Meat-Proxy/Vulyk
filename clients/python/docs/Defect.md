# Defect


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | [optional] 
**created_at** | **datetime** |  | 
**external_key** | **str** |  | [optional] 
**external_url** | **str** |  | 
**id** | **UUID** |  | 
**integration_id** | **UUID** |  | [optional] 
**metadata** | **object** |  | 
**project_id** | **UUID** |  | 
**result_id** | **UUID** |  | [optional] 
**status** | **str** |  | 
**title** | **str** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.defect import Defect

# TODO update the JSON string below
json = "{}"
# create an instance of Defect from a JSON string
defect_instance = Defect.from_json(json)
# print the JSON string representation of the object
print(Defect.to_json())

# convert the object into a dict
defect_dict = defect_instance.to_dict()
# create an instance of Defect from a dict
defect_from_dict = Defect.from_dict(defect_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


