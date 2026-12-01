# UpdateCampaign


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **str** |  | [optional] 
**milestone_id** | **UUID** | Set to link; &#x60;null&#x60; clears. Omit to leave unchanged (#241). | [optional] 
**name** | **str** |  | [optional] 
**parent_id** | **UUID** |  | [optional] 
**sort_order** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.update_campaign import UpdateCampaign

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateCampaign from a JSON string
update_campaign_instance = UpdateCampaign.from_json(json)
# print the JSON string representation of the object
print(UpdateCampaign.to_json())

# convert the object into a dict
update_campaign_dict = update_campaign_instance.to_dict()
# create an instance of UpdateCampaign from a dict
update_campaign_from_dict = UpdateCampaign.from_dict(update_campaign_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


