

# PageTestCaseListItemItemsInner


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**automated** | **Boolean** | True when the case has an &#x60;external_key&#x60; (automation / import link) **or** &#x60;last_automation_at&#x60; (CI/ingest has posted results). |  [optional] |
|**automationId** | **String** |  |  [optional] |
|**createdAt** | **OffsetDateTime** |  |  |
|**customFields** | [**List&lt;CustomFieldValue&gt;**](CustomFieldValue.md) | Values for requested custom-field columns (&#x60;cf_ids&#x60; query param). |  [optional] |
|**description** | **String** |  |  |
|**externalKey** | **String** |  |  [optional] |
|**folderName** | **String** | Folder (suite) display name when filed. |  [optional] |
|**id** | **UUID** |  |  |
|**key** | **String** |  |  |
|**lastRunStatus** | **String** | Latest &#x60;test_results.status&#x60; by executed_at (manual + ingest). Served from denormalized &#x60;test_cases.last_run_status&#x60; (review #11). |  [optional] |
|**precondition** | **String** |  |  |
|**priority** | **String** |  |  |
|**projectId** | **UUID** |  |  |
|**sortOrder** | **Integer** |  |  [optional] |
|**status** | **String** |  |  |
|**suiteId** | **UUID** |  |  [optional] |
|**tagNames** | **List&lt;String&gt;** | Tag names sorted alphabetically. |  [optional] |
|**title** | **String** |  |  |
|**updatedAt** | **OffsetDateTime** |  |  |
|**version** | **Integer** |  |  |



