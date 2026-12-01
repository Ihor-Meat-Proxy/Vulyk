

# IngestRequest


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**artifacts** | **Object** |  |  [optional] |
|**asyncMode** | **Boolean** | When true (or payload is large), enqueue a background job. |  [optional] |
|**content** | **String** | Raw payload (XML or JSON text). Prefer multipart/file via CLI for large bodies. |  |
|**createdByName** | **String** | Optional CI actor / bot display name (stored on the run when provided). |  [optional] |
|**dryRun** | **Boolean** | When true, report cases that would be auto-created without persisting creates. |  [optional] |
|**environment** | **Object** |  |  [optional] |
|**format** | **String** | &#x60;junit&#x60;, &#x60;vulyk_json&#x60;, &#x60;playwright_json&#x60;, or &#x60;pytest_json&#x60; |  |
|**source** | **String** |  |  [optional] |



