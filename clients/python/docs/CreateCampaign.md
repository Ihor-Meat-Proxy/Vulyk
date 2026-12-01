# CreateCampaign


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **str** |  | [optional] 
**milestone_id** | **UUID** | Optional milestone / release (#241). | [optional] 
**name** | **str** |  | 
**parent_id** | **UUID** |  | [optional] 
**sort_order** | **int** |  | [optional] 

## Example

```python
from vulyk_client.models.create_campaign import CreateCampaign

# TODO update the JSON string below
json = "{}"
# create an instance of CreateCampaign from a JSON string
create_campaign_instance = CreateCampaign.from_json(json)
# print the JSON string representation of the object
print(CreateCampaign.to_json())

# convert the object into a dict
create_campaign_dict = create_campaign_instance.to_dict()
# create an instance of CreateCampaign from a dict
create_campaign_from_dict = CreateCampaign.from_dict(create_campaign_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


