

# UpdatesStatus


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**activeJob** | [**UpdateJobPublic**](UpdateJobPublic.md) |  |  [optional] |
|**capability** | **UpdatesCapability** |  |  |
|**checkIntervalHours** | **Long** |  |  |
|**currentVersion** | **String** |  |  |
|**githubRepo** | **String** |  |  |
|**lastCheckErrorAt** | **String** | RFC3339 timestamp of the last failed check. |  [optional] |
|**lastCheckErrorCode** | **String** | Stable machine code for the last failed check (&#x60;git_host_rate_limit&#x60;, …). |  [optional] |
|**lastCheckErrorResetAt** | **String** | RFC3339 rate-limit reset time when known (&#x60;x-ratelimit-reset&#x60;). |  [optional] |
|**lastCheckedAt** | **String** | RFC3339 time of the last check **attempt** (success or failure).  Always advanced on both success and failure so auto-check interval / backoff can suppress hammering GitHub. Last-good &#x60;latest_*&#x60; metadata is kept separately on failure. |  [optional] |
|**latestNotes** | **String** |  |  [optional] |
|**latestUrl** | **String** |  |  [optional] |
|**latestVersion** | **String** |  |  [optional] |
|**manualCommand** | **String** |  |  |
|**retention** | [**VersionBackupRetention**](VersionBackupRetention.md) |  |  |
|**rollback** | [**RollbackPointInfo**](RollbackPointInfo.md) |  |  [optional] |
|**rollbackCommand** | **String** |  |  |
|**updateAvailable** | **Boolean** |  |  |
|**versionBackups** | [**List&lt;VersionBackupInfo&gt;**](VersionBackupInfo.md) |  |  |



