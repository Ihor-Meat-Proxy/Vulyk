

# CreateAutomationRepo


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**actionsToken** | **String** | GitHub Actions write token (workflow_dispatch); encrypted at rest. |  [optional] |
|**branch** | **String** |  |  [optional] |
|**ciWorkflowFile** | **String** |  |  [optional] |
|**ciWorkflowRef** | **String** |  |  [optional] |
|**name** | **String** |  |  |
|**pollIntervalMinutes** | **Integer** | Poll interval minutes; omit for default 15; &#x60;0&#x60; disables. |  [optional] |
|**projectIds** | **List&lt;UUID&gt;** | Projects to attach (many-to-many). |  [optional] |
|**provider** | **String** |  |  |
|**remoteUrl** | **String** |  |  |
|**subpath** | **String** |  |  [optional] |
|**token** | **String** |  |  [optional] |



