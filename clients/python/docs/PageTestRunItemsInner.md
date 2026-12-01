# PageTestRunItemsInner


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**artifacts** | **object** |  | 
**blocked_count** | **int** |  | 
**ci_branch** | **str** |  | [optional] 
**ci_commit** | **str** |  | [optional] 
**ci_provider** | **str** |  | [optional] 
**ci_repo** | **str** |  | [optional] 
**created_at** | **datetime** |  | 
**created_by_name** | **str** |  | [optional] 
**description** | **str** |  | 
**display_id** | **str** | Human-readable never-reused id, e.g. &#x60;VQA-R-42&#x60;. | 
**duration_ms** | **int** |  | [optional] 
**environment** | **object** |  | 
**external_ref** | **str** |  | [optional] 
**fail_count** | **int** |  | 
**finished_at** | **datetime** |  | [optional] 
**id** | **UUID** |  | 
**is_sample** | **bool** | Seeded demo run (admin sample-data remove targets these). | [optional] 
**iteration_id** | **UUID** |  | [optional] 
**job_url** | **str** |  | [optional] 
**lifecycle** | **str** | &#x60;legacy&#x60; (auto-close on ingest) or &#x60;ci&#x60; (open → in_progress → closed). | [optional] 
**meta** | **object** |  | 
**milestone_id** | **UUID** | Optional milestone / release link (#241). | [optional] 
**name** | **str** |  | 
**pass_count** | **int** |  | 
**pipeline_url** | **str** |  | [optional] 
**plan_id** | **UUID** |  | [optional] 
**project_id** | **UUID** |  | 
**seq_number** | **int** | Per-project monotonic sequence (never reused after delete). | 
**skip_count** | **int** |  | 
**slug** | **str** | Canonical URL slug, e.g. &#x60;VQA-R-jenkins-42-20261116T163512Z&#x60;. | 
**source** | **str** |  | 
**started_at** | **datetime** |  | [optional] 
**status** | **str** |  | 
**suite_name** | **str** |  | [optional] 
**updated_at** | **datetime** |  | 

## Example

```python
from vulyk_client.models.page_test_run_items_inner import PageTestRunItemsInner

# TODO update the JSON string below
json = "{}"
# create an instance of PageTestRunItemsInner from a JSON string
page_test_run_items_inner_instance = PageTestRunItemsInner.from_json(json)
# print the JSON string representation of the object
print(PageTestRunItemsInner.to_json())

# convert the object into a dict
page_test_run_items_inner_dict = page_test_run_items_inner_instance.to_dict()
# create an instance of PageTestRunItemsInner from a dict
page_test_run_items_inner_from_dict = PageTestRunItemsInner.from_dict(page_test_run_items_inner_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


