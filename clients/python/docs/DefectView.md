# DefectView

Enriched defect row for the Defects page (#242).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_id** | **UUID** |  | [optional] 
**case_key** | **str** |  | [optional] 
**case_title** | **str** |  | [optional] 
**created_at** | **datetime** |  | 
**external_key** | **str** |  | [optional] 
**external_url** | **str** |  | 
**id** | **UUID** |  | 
**integration_id** | **UUID** |  | [optional] 
**integration_kind** | **str** |  | [optional] 
**integration_name** | **str** |  | [optional] 
**metadata** | **object** |  | 
**project_id** | **UUID** |  | 
**result_id** | **UUID** |  | [optional] 
**status** | **str** |  | 
**title** | **str** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.defect_view import DefectView

# TODO update the JSON string below
json = "{}"
# create an instance of DefectView from a JSON string
defect_view_instance = DefectView.from_json(json)
# print the JSON string representation of the object
print(DefectView.to_json())

# convert the object into a dict
defect_view_dict = defect_view_instance.to_dict()
# create an instance of DefectView from a dict
defect_view_from_dict = DefectView.from_dict(defect_view_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


