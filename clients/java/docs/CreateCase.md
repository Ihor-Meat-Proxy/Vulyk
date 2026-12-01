

# CreateCase


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**automationId** | **String** | Stable automation / CI identifier (unique per project when set). |  [optional] |
|**description** | **String** |  |  [optional] |
|**externalKey** | **String** | Original external identifier from an import (stored separately from the Vulyk key). |  [optional] |
|**key** | **String** | Ignored when present — keys are allocated automatically. Kept optional for API compat. |  [optional] |
|**precondition** | **String** |  |  [optional] |
|**priority** | **String** |  |  [optional] |
|**sortOrder** | **Integer** |  |  [optional] |
|**status** | **String** |  |  [optional] |
|**steps** | [**List&lt;CreateStep&gt;**](CreateStep.md) |  |  [optional] |
|**suiteId** | **UUID** |  |  [optional] |
|**tagIds** | **List&lt;UUID&gt;** |  |  [optional] |
|**tagNames** | **List&lt;String&gt;** |  |  [optional] |
|**title** | **String** |  |  |



