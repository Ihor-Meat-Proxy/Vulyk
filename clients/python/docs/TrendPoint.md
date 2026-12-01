# TrendPoint


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**bucket** | **str** |  | 
**counts** | [**StatusCounts**](StatusCounts.md) |  | 
**pass_rate** | **float** |  | 
**run_id** | **UUID** |  | [optional] 
**run_name** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.trend_point import TrendPoint

# TODO update the JSON string below
json = "{}"
# create an instance of TrendPoint from a JSON string
trend_point_instance = TrendPoint.from_json(json)
# print the JSON string representation of the object
print(TrendPoint.to_json())

# convert the object into a dict
trend_point_dict = trend_point_instance.to_dict()
# create an instance of TrendPoint from a dict
trend_point_from_dict = TrendPoint.from_dict(trend_point_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


