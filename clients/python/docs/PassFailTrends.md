# PassFailTrends


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**granularity** | **str** |  | 
**points** | [**List[TrendPoint]**](TrendPoint.md) |  | 
**project_id** | **UUID** |  | 

## Example

```python
from vulyk_client.models.pass_fail_trends import PassFailTrends

# TODO update the JSON string below
json = "{}"
# create an instance of PassFailTrends from a JSON string
pass_fail_trends_instance = PassFailTrends.from_json(json)
# print the JSON string representation of the object
print(PassFailTrends.to_json())

# convert the object into a dict
pass_fail_trends_dict = pass_fail_trends_instance.to_dict()
# create an instance of PassFailTrends from a dict
pass_fail_trends_from_dict = PassFailTrends.from_dict(pass_fail_trends_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


