

# RunReportDetail

Detailed run header for the reports drill-down view.

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**artifacts** | **Object** |  |  |
|**branch** | **String** |  |  [optional] |
|**commit** | **String** |  |  [optional] |
|**counts** | [**StatusCounts**](StatusCounts.md) |  |  |
|**createdByName** | **String** |  |  [optional] |
|**description** | **String** |  |  |
|**durationMs** | **Long** |  |  [optional] |
|**environment** | **Object** |  |  |
|**environmentLabel** | **String** |  |  [optional] |
|**externalRef** | **String** |  |  [optional] |
|**finishedAt** | **OffsetDateTime** |  |  [optional] |
|**meta** | **Object** |  |  |
|**name** | **String** |  |  |
|**passRate** | **Double** |  |  |
|**pipelineUrl** | **String** |  |  [optional] |
|**projectId** | **UUID** |  |  |
|**runId** | **UUID** |  |  |
|**source** | **String** | Raw source (&#x60;manual&#x60;, &#x60;ci&#x60;, &#x60;junit&#x60;, &#x60;api&#x60;, …). |  |
|**sourceKind** | **String** | Coarse kind for UI: &#x60;manual&#x60; | &#x60;automated&#x60; | &#x60;ci&#x60;. |  |
|**startedAt** | **OffsetDateTime** |  |  [optional] |
|**status** | **String** |  |  |



