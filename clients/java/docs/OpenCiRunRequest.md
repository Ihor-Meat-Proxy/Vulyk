

# OpenCiRunRequest


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**artifacts** | **Object** |  |  [optional] |
|**automationRepoId** | **UUID** | Optional linked automation repository (must belong to the project). |  [optional] |
|**branch** | **String** |  |  [optional] |
|**cadence** | **String** |  |  [optional] |
|**campaign** | **String** | Campaign / iteration names (auto-create when ids omitted). |  [optional] |
|**campaignId** | **UUID** |  |  [optional] |
|**commit** | **String** |  |  [optional] |
|**createdByName** | **String** |  |  [optional] |
|**environment** | **Object** |  |  [optional] |
|**externalRef** | **String** | Idempotency key (e.g. &#x60;github:run_id:attempt&#x60;). |  [optional] |
|**iteration** | **String** |  |  [optional] |
|**iterationId** | **UUID** |  |  [optional] |
|**jobUrl** | **String** |  |  [optional] |
|**meta** | **Object** |  |  [optional] |
|**name** | **String** | Display name (fallback for suite_name). |  [optional] |
|**pipelineUrl** | **String** |  |  [optional] |
|**plannedTotal** | **Long** | Expected case/result count (e.g. Playwright suite size). Stored in &#x60;test_runs.meta.planned_total&#x60; so live progress can use a stable total. |  [optional] |
|**provider** | **String** | CI provider hint: &#x60;github&#x60;, &#x60;gitlab&#x60;, &#x60;jenkins&#x60;, &#x60;forgejo&#x60;, &#x60;gitea&#x60;, &#x60;woodpecker&#x60;, &#x60;bitbucket&#x60;, &#x60;other&#x60;. |  [optional] |
|**repo** | **String** | &#x60;owner/repo&#x60; or path. |  [optional] |
|**start** | **Boolean** | When true, create as &#x60;in_progress&#x60; instead of &#x60;open&#x60;. |  [optional] |
|**suiteName** | **String** |  |  [optional] |



