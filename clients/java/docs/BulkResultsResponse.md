

# BulkResultsResponse


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**autoCreatedCases** | [**List&lt;AutoCreatedCaseSummary&gt;**](AutoCreatedCaseSummary.md) | Draft cases created (or previewed) for unmatched results under the project policy. |  [optional] |
|**dryRun** | **Boolean** | Echo of the request dry-run flag. |  [optional] |
|**idempotentReplays** | **Long** | Duplicate &#x60;(external_id, status)&#x60; retries within the same run that were skipped. |  [optional] |
|**inserted** | **Long** |  |  |
|**jobId** | **UUID** |  |  [optional] |
|**unmatchedCaseKeys** | **List&lt;String&gt;** |  |  |
|**updated** | **Long** |  |  |



