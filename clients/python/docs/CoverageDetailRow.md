# CoverageDetailRow


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cases_failed** | **int** |  | 
**cases_passed** | **int** |  | 
**covered** | **bool** |  | 
**external_key** | **str** |  | [optional] 
**linked_cases** | [**List[CoverageLinkedCase]**](CoverageLinkedCase.md) |  | 
**pass_percent** | **float** |  | 
**requirement_id** | **UUID** |  | 
**source** | **str** |  | 
**title** | **str** |  | 

## Example

```python
from vulyk_client.models.coverage_detail_row import CoverageDetailRow

# TODO update the JSON string below
json = "{}"
# create an instance of CoverageDetailRow from a JSON string
coverage_detail_row_instance = CoverageDetailRow.from_json(json)
# print the JSON string representation of the object
print(CoverageDetailRow.to_json())

# convert the object into a dict
coverage_detail_row_dict = coverage_detail_row_instance.to_dict()
# create an instance of CoverageDetailRow from a dict
coverage_detail_row_from_dict = CoverageDetailRow.from_dict(coverage_detail_row_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


