

# RunInCiRequest

Trigger a GitHub workflow_dispatch for selected cases / a prior suite.

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**caseIds** | **List&lt;UUID&gt;** | Case UUIDs to include (keys resolved server-side). |  [optional] |
|**caseKeys** | **List&lt;String&gt;** | Explicit case keys (merged with resolved ids). |  [optional] |
|**repoId** | **UUID** | Automation repo that holds the Actions write token + workflow settings. |  [optional] |
|**runName** | **String** |  |  [optional] |
|**sourceRunId** | **UUID** | Re-run cases from an existing suite/run. |  [optional] |



