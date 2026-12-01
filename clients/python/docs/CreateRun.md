# CreateRun


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_ids** | **List[UUID]** |  | [optional] 
**case_statuses** | **List[str]** |  | [optional] 
**configuration_ids** | **List[UUID]** | Library configuration ids for matrix expansion (#238). Empty &#x3D; no matrix (run items keep &#x60;configuration_id&#x60; NULL). Selected configs are grouped by group; the cartesian product across groups becomes run_configurations. | [optional] 
**description** | **str** |  | [optional] 
**external_ref** | **str** |  | [optional] 
**include_all_cases** | **bool** | When true, include every project case if no other selectors are set. | [optional] 
**meta** | **object** |  | [optional] 
**milestone_id** | **UUID** | Optional milestone / release (#241). | [optional] 
**name** | **str** |  | 
**plan_id** | **UUID** |  | [optional] 
**source** | **str** |  | [optional] 
**start** | **bool** | Start the run immediately (status&#x3D;in_progress) when creating with items. | [optional] 
**status** | **str** | MCP/CLI-compatible initial status (default draft; ignored when &#x60;start&#x60; is true). | [optional] 
**suite_ids** | **List[UUID]** |  | [optional] 
**tag_names** | **List[str]** |  | [optional] 

## Example

```python
from vulyk_client.models.create_run import CreateRun

# TODO update the JSON string below
json = "{}"
# create an instance of CreateRun from a JSON string
create_run_instance = CreateRun.from_json(json)
# print the JSON string representation of the object
print(CreateRun.to_json())

# convert the object into a dict
create_run_dict = create_run_instance.to_dict()
# create an instance of CreateRun from a dict
create_run_from_dict = CreateRun.from_dict(create_run_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


