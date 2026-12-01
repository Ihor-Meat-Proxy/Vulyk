# PassRatePoint


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **datetime** |  | 
**failed** | **int** |  | 
**pass_rate** | **float** |  | 
**passed** | **int** |  | 
**run_id** | **UUID** |  | 
**run_name** | **str** |  | 
**total** | **int** |  | 

## Example

```python
from vulyk_client.models.pass_rate_point import PassRatePoint

# TODO update the JSON string below
json = "{}"
# create an instance of PassRatePoint from a JSON string
pass_rate_point_instance = PassRatePoint.from_json(json)
# print the JSON string representation of the object
print(PassRatePoint.to_json())

# convert the object into a dict
pass_rate_point_dict = pass_rate_point_instance.to_dict()
# create an instance of PassRatePoint from a dict
pass_rate_point_from_dict = PassRatePoint.from_dict(pass_rate_point_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


