

# LlmContextSelection


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**caseIds** | **List&lt;UUID&gt;** | Existing cases to include as examples / coverage context. |  [optional] |
|**documentIds** | **List&lt;UUID&gt;** | Uploaded project documents (text/markdown MVP). |  [optional] |
|**excludePaths** | **List&lt;String&gt;** | Path exclude filters (exact path or prefix ending with &#x60;/&#x60;). |  [optional] |
|**filePaths** | **List&lt;String&gt;** | Restrict repo files to these exact paths (when non-empty, include/exclude ignored). |  [optional] |
|**includePaths** | **List&lt;String&gt;** | Path include filters (exact path or prefix ending with &#x60;/&#x60;). |  [optional] |
|**repoId** | **UUID** | Linked automation repo whose indexed files may be included. |  [optional] |
|**repoQuery** | **String** | Optional BM25 query when selecting repo files without explicit paths. |  [optional] |
|**requirementIds** | **List&lt;UUID&gt;** |  |  [optional] |
|**requirementsText** | **String** | Free-text requirements (merged with resolved requirement_ids). |  [optional] |
|**tokenBudget** | **Long** | Soft token budget for assembly / preview (default 8000). |  [optional] |



