# DiffCompareResult


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**base_ref** | **str** |  | 
**base_sha** | **str** |  | [optional] 
**files** | [**List[DiffFileEntry]**](DiffFileEntry.md) |  | 
**head_ref** | **str** |  | 
**head_sha** | **str** |  | [optional] 
**total_approx_tokens** | **int** |  | 

## Example

```python
from vulyk_client.models.diff_compare_result import DiffCompareResult

# TODO update the JSON string below
json = "{}"
# create an instance of DiffCompareResult from a JSON string
diff_compare_result_instance = DiffCompareResult.from_json(json)
# print the JSON string representation of the object
print(DiffCompareResult.to_json())

# convert the object into a dict
diff_compare_result_dict = diff_compare_result_instance.to_dict()
# create an instance of DiffCompareResult from a dict
diff_compare_result_from_dict = DiffCompareResult.from_dict(diff_compare_result_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


