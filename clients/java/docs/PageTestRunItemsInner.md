

# PageTestRunItemsInner


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**artifacts** | **Object** |  |  |
|**blockedCount** | **Integer** |  |  |
|**ciBranch** | **String** |  |  [optional] |
|**ciCommit** | **String** |  |  [optional] |
|**ciProvider** | **String** |  |  [optional] |
|**ciRepo** | **String** |  |  [optional] |
|**createdAt** | **OffsetDateTime** |  |  |
|**createdByName** | **String** |  |  [optional] |
|**description** | **String** |  |  |
|**displayId** | **String** | Human-readable never-reused id, e.g. &#x60;VQA-R-42&#x60;. |  |
|**durationMs** | **Long** |  |  [optional] |
|**environment** | **Object** |  |  |
|**externalRef** | **String** |  |  [optional] |
|**failCount** | **Integer** |  |  |
|**finishedAt** | **OffsetDateTime** |  |  [optional] |
|**id** | **UUID** |  |  |
|**isSample** | **Boolean** | Seeded demo run (admin sample-data remove targets these). |  [optional] |
|**iterationId** | **UUID** |  |  [optional] |
|**jobUrl** | **String** |  |  [optional] |
|**lifecycle** | **String** | &#x60;legacy&#x60; (auto-close on ingest) or &#x60;ci&#x60; (open → in_progress → closed). |  [optional] |
|**meta** | **Object** |  |  |
|**milestoneId** | **UUID** | Optional milestone / release link (#241). |  [optional] |
|**name** | **String** |  |  |
|**passCount** | **Integer** |  |  |
|**pipelineUrl** | **String** |  |  [optional] |
|**planId** | **UUID** |  |  [optional] |
|**projectId** | **UUID** |  |  |
|**seqNumber** | **Integer** | Per-project monotonic sequence (never reused after delete). |  |
|**skipCount** | **Integer** |  |  |
|**slug** | **String** | Canonical URL slug, e.g. &#x60;VQA-R-jenkins-42-20261116T163512Z&#x60;. |  |
|**source** | **String** |  |  |
|**startedAt** | **OffsetDateTime** |  |  [optional] |
|**status** | **String** |  |  |
|**suiteName** | **String** |  |  [optional] |
|**updatedAt** | **OffsetDateTime** |  |  |



