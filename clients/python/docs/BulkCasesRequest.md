# BulkCasesRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** |  | 
**case_ids** | **List[UUID]** |  | 
**clear_suite** | **bool** |  | [optional] 
**custom_field_values** | [**List[SetCustomFieldValue]**](SetCustomFieldValue.md) | Used with action &#x60;set_custom_fields&#x60;. | [optional] 
**priority** | **str** |  | [optional] 
**status** | **str** |  | [optional] 
**suite_id** | **UUID** |  | [optional] 
**tag_ids** | **List[UUID]** |  | [optional] 
**tag_names** | **List[str]** |  | [optional] 

## Example

```python
from vulyk_client.models.bulk_cases_request import BulkCasesRequest

# TODO update the JSON string below
json = "{}"
# create an instance of BulkCasesRequest from a JSON string
bulk_cases_request_instance = BulkCasesRequest.from_json(json)
# print the JSON string representation of the object
print(BulkCasesRequest.to_json())

# convert the object into a dict
bulk_cases_request_dict = bulk_cases_request_instance.to_dict()
# create an instance of BulkCasesRequest from a dict
bulk_cases_request_from_dict = BulkCasesRequest.from_dict(bulk_cases_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


