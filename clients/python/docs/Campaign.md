# Campaign


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_at** | **datetime** |  | 
**description** | **str** |  | 
**display_id** | **str** | Human-readable never-reused id, e.g. &#x60;VQA-C-3&#x60;. | 
**id** | **UUID** |  | 
**milestone_id** | **UUID** | Optional milestone / release link (#241). | [optional] 
**name** | **str** |  | 
**parent_id** | **UUID** |  | [optional] 
**project_id** | **UUID** |  | 
**seq_number** | **int** | Per-project monotonic sequence (never reused after delete). | 
**sort_order** | **int** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.campaign import Campaign

# TODO update the JSON string below
json = "{}"
# create an instance of Campaign from a JSON string
campaign_instance = Campaign.from_json(json)
# print the JSON string representation of the object
print(Campaign.to_json())

# convert the object into a dict
campaign_dict = campaign_instance.to_dict()
# create an instance of Campaign from a dict
campaign_from_dict = Campaign.from_dict(campaign_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


