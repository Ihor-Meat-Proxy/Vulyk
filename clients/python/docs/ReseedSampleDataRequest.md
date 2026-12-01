# ReseedSampleDataRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**locale** | **str** | Locale for seeded strings (defaults to instance default). | [optional] 

## Example

```python
from vulyk_client.models.reseed_sample_data_request import ReseedSampleDataRequest

# TODO update the JSON string below
json = "{}"
# create an instance of ReseedSampleDataRequest from a JSON string
reseed_sample_data_request_instance = ReseedSampleDataRequest.from_json(json)
# print the JSON string representation of the object
print(ReseedSampleDataRequest.to_json())

# convert the object into a dict
reseed_sample_data_request_dict = reseed_sample_data_request_instance.to_dict()
# create an instance of ReseedSampleDataRequest from a dict
reseed_sample_data_request_from_dict = ReseedSampleDataRequest.from_dict(reseed_sample_data_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


