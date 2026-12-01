

# AutomationRepoPublic


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**branch** | **String** |  |  |
|**chunkCount** | **Integer** |  |  |
|**ciWorkflowFile** | **String** | Workflow file/id for &#x60;workflow_dispatch&#x60; (empty &#x3D; not configured). |  |
|**ciWorkflowRef** | **String** |  |  |
|**commitSha** | **String** |  |  [optional] |
|**createdAt** | **OffsetDateTime** |  |  |
|**fileCount** | **Integer** |  |  |
|**hasActionsToken** | **Boolean** | Encrypted Actions write token is set (workflow_dispatch). |  |
|**hasToken** | **Boolean** |  |  |
|**id** | **UUID** |  |  |
|**indexStatus** | **String** |  |  |
|**isDefault** | **Boolean** | When listing for a project: whether this repo is that project&#39;s default. |  [optional] |
|**lastIndexError** | **String** |  |  [optional] |
|**lastIndexTrigger** | **String** | How the last index was triggered: &#x60;manual&#x60; | &#x60;webhook&#x60; | &#x60;poll&#x60;. |  [optional] |
|**lastIndexedAt** | **OffsetDateTime** |  |  [optional] |
|**name** | **String** |  |  |
|**pollIntervalMinutes** | **Integer** | Poll interval in minutes; &#x60;0&#x60; disables polling. |  |
|**projectId** | **UUID** | Legacy singular project link (first/default); prefer &#x60;project_ids&#x60;. |  [optional] |
|**projectIds** | **List&lt;UUID&gt;** |  |  |
|**provider** | **String** |  |  |
|**remoteUrl** | **String** |  |  |
|**subpath** | **String** |  |  |
|**updatedAt** | **OffsetDateTime** |  |  |
|**webhookSecret** | **String** | Per-repo webhook shared secret (GitHub HMAC / GitLab token). |  |
|**webhookUrl** | **String** | Absolute webhook URL when &#x60;VULYK_BASE_URL&#x60; is set; otherwise a path. |  |



