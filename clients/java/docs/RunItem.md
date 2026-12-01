

# RunItem


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**assignee** | **String** |  |  [optional] |
|**caseId** | **UUID** |  |  |
|**comment** | **String** |  |  |
|**configurationId** | **UUID** | Run matrix cell (&#x60;run_configurations.id&#x60;) for configuration expansion (#238). Null when CreateRun omits &#x60;configuration_ids&#x60;. |  [optional] |
|**createdAt** | **OffsetDateTime** |  |  |
|**datasetRowId** | **UUID** | Dataset row for data-driven expansion (#237). Null when the case has no dataset. |  [optional] |
|**executedAt** | **OffsetDateTime** |  |  [optional] |
|**id** | **UUID** |  |  |
|**runId** | **UUID** |  |  |
|**sortOrder** | **Integer** |  |  |
|**status** | **String** |  |  |
|**updatedAt** | **OffsetDateTime** |  |  |



