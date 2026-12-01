

# PageTestResultItemsInner


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**assignee** | **String** |  |  [optional] |
|**caseId** | **UUID** |  |  [optional] |
|**caseVersion** | **Integer** | Case version at the time of execution. |  [optional] |
|**configurationId** | **UUID** | Run matrix cell used for this result (#238). Distinct from legacy &#x60;environment&#x60; / &#x60;environment_vars&#x60; TEXT columns. |  [optional] |
|**configurationValues** | **Object** | Snapshot of configuration variable → value at execute time. |  [optional] |
|**createdAt** | **OffsetDateTime** |  |  |
|**datasetRowId** | **UUID** | Dataset row used for this result (#237). Distinct from legacy CI &#x60;dataset&#x60; TEXT. |  [optional] |
|**datasetValues** | **Object** | Snapshot of parameter → value at execute time. |  [optional] |
|**durationMs** | **Integer** |  |  [optional] |
|**elapsedMs** | **Integer** |  |  [optional] |
|**executedAt** | **OffsetDateTime** |  |  |
|**executedBy** | **UUID** | User who recorded this result (nullable for anonymous / CI ingest). |  [optional] |
|**externalId** | **String** |  |  [optional] |
|**id** | **UUID** |  |  |
|**message** | **String** |  |  |
|**raw** | **Object** |  |  [optional] |
|**runId** | **UUID** |  |  |
|**runItemId** | **UUID** |  |  [optional] |
|**source** | **String** |  |  |
|**status** | **String** |  |  |



