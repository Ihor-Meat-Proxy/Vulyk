# RunItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**assignee** | **str** |  | [optional] 
**case_id** | **UUID** |  | 
**comment** | **str** |  | 
**configuration_id** | **UUID** | Run matrix cell (&#x60;run_configurations.id&#x60;) for configuration expansion (#238). Null when CreateRun omits &#x60;configuration_ids&#x60;. | [optional] 
**created_at** | **datetime** |  | 
**dataset_row_id** | **UUID** | Dataset row for data-driven expansion (#237). Null when the case has no dataset. | [optional] 
**executed_at** | **datetime** |  | [optional] 
**id** | **UUID** |  | 
**run_id** | **UUID** |  | 
**sort_order** | **int** |  | 
**status** | **str** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.run_item import RunItem

# TODO update the JSON string below
json = "{}"
# create an instance of RunItem from a JSON string
run_item_instance = RunItem.from_json(json)
# print the JSON string representation of the object
print(RunItem.to_json())

# convert the object into a dict
run_item_dict = run_item_instance.to_dict()
# create an instance of RunItem from a dict
run_item_from_dict = RunItem.from_dict(run_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


