

# RunCaseResultRow

One case row in a run report (paginated).

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**assignee** | **String** |  |  [optional] |
|**attachmentCount** | **Long** |  |  |
|**attachments** | [**List&lt;RunResultAttachment&gt;**](RunResultAttachment.md) |  |  |
|**caseId** | **UUID** |  |  |
|**caseKey** | **String** |  |  |
|**caseTitle** | **String** |  |  |
|**comment** | **String** |  |  |
|**comparison** | **String** | &#x60;newly_failing&#x60; | &#x60;fixed&#x60; | &#x60;flaky&#x60; | &#x60;unchanged&#x60; | null |  [optional] |
|**defectCount** | **Long** |  |  |
|**defects** | [**List&lt;RunResultDefect&gt;**](RunResultDefect.md) |  |  |
|**durationMs** | **Long** |  |  [optional] |
|**executedByName** | **String** |  |  [optional] |
|**folderPath** | **String** |  |  |
|**previousStatus** | **String** |  |  [optional] |
|**priority** | **String** |  |  |
|**resultId** | **UUID** |  |  [optional] |
|**runItemId** | **UUID** |  |  [optional] |
|**status** | **String** |  |  |
|**suiteId** | **UUID** |  |  [optional] |



