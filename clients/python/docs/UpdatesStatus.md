# UpdatesStatus


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active_job** | [**UpdateJobPublic**](UpdateJobPublic.md) |  | [optional] 
**capability** | [**UpdatesCapability**](UpdatesCapability.md) |  | 
**check_interval_hours** | **int** |  | 
**current_version** | **str** |  | 
**github_repo** | **str** |  | 
**last_check_error_at** | **str** | RFC3339 timestamp of the last failed check. | [optional] 
**last_check_error_code** | **str** | Stable machine code for the last failed check (&#x60;git_host_rate_limit&#x60;, …). | [optional] 
**last_check_error_reset_at** | **str** | RFC3339 rate-limit reset time when known (&#x60;x-ratelimit-reset&#x60;). | [optional] 
**last_checked_at** | **str** | RFC3339 time of the last check **attempt** (success or failure).  Always advanced on both success and failure so auto-check interval / backoff can suppress hammering GitHub. Last-good &#x60;latest_*&#x60; metadata is kept separately on failure. | [optional] 
**latest_notes** | **str** |  | [optional] 
**latest_url** | **str** |  | [optional] 
**latest_version** | **str** |  | [optional] 
**manual_command** | **str** |  | 
**retention** | [**VersionBackupRetention**](VersionBackupRetention.md) |  | 
**rollback** | [**RollbackPointInfo**](RollbackPointInfo.md) |  | [optional] 
**rollback_command** | **str** |  | 
**update_available** | **bool** |  | 
**version_backups** | [**List[VersionBackupInfo]**](VersionBackupInfo.md) |  | 

## Example

```python
from vulyk_client.models.updates_status import UpdatesStatus

# TODO update the JSON string below
json = "{}"
# create an instance of UpdatesStatus from a JSON string
updates_status_instance = UpdatesStatus.from_json(json)
# print the JSON string representation of the object
print(UpdatesStatus.to_json())

# convert the object into a dict
updates_status_dict = updates_status_instance.to_dict()
# create an instance of UpdatesStatus from a dict
updates_status_from_dict = UpdatesStatus.from_dict(updates_status_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


