# BulkCasesResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** |  | 
**affected** | **int** |  | 

## Example

```python
from vulyk_client.models.bulk_cases_response import BulkCasesResponse

# TODO update the JSON string below
json = "{}"
# create an instance of BulkCasesResponse from a JSON string
bulk_cases_response_instance = BulkCasesResponse.from_json(json)
# print the JSON string representation of the object
print(BulkCasesResponse.to_json())

# convert the object into a dict
bulk_cases_response_dict = bulk_cases_response_instance.to_dict()
# create an instance of BulkCasesResponse from a dict
bulk_cases_response_from_dict = BulkCasesResponse.from_dict(bulk_cases_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


