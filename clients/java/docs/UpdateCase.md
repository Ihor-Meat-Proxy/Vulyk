

# UpdateCase


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**automationId** | **String** | Stable automation / CI identifier. &#x60;Some(\&quot;\&quot;)&#x60; clears; omit / null keeps existing. |  [optional] |
|**changeSummary** | **String** |  |  [optional] |
|**clearSuite** | **Boolean** | When true, clear suite_id (move case to project root / unfiled). |  [optional] |
|**description** | **String** |  |  [optional] |
|**expectedVersion** | **Integer** | When set, update fails with 409 unless the case is still at this version (optimistic concurrency / review #7). Omit for last-write-wins clients. |  [optional] |
|**externalKey** | **String** |  |  [optional] |
|**precondition** | **String** |  |  [optional] |
|**priority** | **String** |  |  [optional] |
|**sortOrder** | **Integer** |  |  [optional] |
|**status** | **String** |  |  [optional] |
|**steps** | [**List&lt;CreateStep&gt;**](CreateStep.md) |  |  [optional] |
|**suiteId** | **UUID** |  |  [optional] |
|**tagIds** | **List&lt;UUID&gt;** |  |  [optional] |
|**tagNames** | **List&lt;String&gt;** |  |  [optional] |
|**title** | **String** |  |  [optional] |



