

# GenerateCasesRequest


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**caseIds** | **List&lt;UUID&gt;** | Existing cases to include as context (#245). |  [optional] |
|**configId** | **UUID** |  |  [optional] |
|**count** | **Integer** |  |  [optional] |
|**documentIds** | **List&lt;UUID&gt;** | Uploaded project document ids (#245). |  [optional] |
|**excludePaths** | **List&lt;String&gt;** |  |  [optional] |
|**filePaths** | **List&lt;String&gt;** |  |  [optional] |
|**includePaths** | **List&lt;String&gt;** |  |  [optional] |
|**persist** | **Boolean** | When true, persist generated drafts as cases (still reviewable). |  [optional] |
|**repoId** | **UUID** | Linked automation repo for indexed file context (#245). |  [optional] |
|**repoQuery** | **String** |  |  [optional] |
|**requirementIds** | **List&lt;UUID&gt;** |  |  [optional] |
|**requirementsText** | **String** | Free-text requirements (used when requirement_ids is empty). |  [optional] |
|**suiteId** | **UUID** |  |  [optional] |
|**tokenBudget** | **Long** | Soft token budget when assembling context (default 8000). |  [optional] |



