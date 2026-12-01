# Iteration


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cadence** | **str** |  | 
**campaign_id** | **UUID** |  | 
**created_at** | **datetime** |  | 
**description** | **str** |  | 
**display_id** | **str** | Human-readable never-reused id, e.g. &#x60;VQA-IT-17&#x60;. | 
**id** | **UUID** |  | 
**mode** | **str** |  | 
**name** | **str** |  | 
**project_id** | **UUID** |  | 
**reference** | **str** |  | 
**scheduled_end** | **datetime** |  | [optional] 
**scheduled_start** | **datetime** |  | [optional] 
**seq_number** | **int** | Per-project monotonic sequence (never reused after delete). | 
**status** | **str** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.iteration import Iteration

# TODO update the JSON string below
json = "{}"
# create an instance of Iteration from a JSON string
iteration_instance = Iteration.from_json(json)
# print the JSON string representation of the object
print(Iteration.to_json())

# convert the object into a dict
iteration_dict = iteration_instance.to_dict()
# create an instance of Iteration from a dict
iteration_from_dict = Iteration.from_dict(iteration_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


