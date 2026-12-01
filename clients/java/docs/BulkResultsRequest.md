

# BulkResultsRequest


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**dryRun** | **Boolean** | When true, report cases that would be auto-created without persisting creates. |  [optional] |
|**results** | [**List&lt;BulkResultItem&gt;**](BulkResultItem.md) |  |  |
|**upsert** | **Boolean** | Deprecated: results are append-only. When true with a matching external_id, a new history row is still inserted (never overwritten). Kept for API compat. |  [optional] |



