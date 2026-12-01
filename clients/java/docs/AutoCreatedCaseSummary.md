

# AutoCreatedCaseSummary

Summary of a draft case auto-created (or that would be created under dry-run) for an unmatched CI result.

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**automationId** | **String** |  |  [optional] |
|**caseId** | **UUID** | Set when the case was actually persisted; &#x60;null&#x60; under dry-run. |  [optional] |
|**key** | **String** | Allocated Vulyk key when persisted; &#x60;null&#x60; under dry-run. |  [optional] |
|**matchedBy** | **String** | Lookup token that failed to match (case key / automation_id). |  |
|**title** | **String** |  |  |



