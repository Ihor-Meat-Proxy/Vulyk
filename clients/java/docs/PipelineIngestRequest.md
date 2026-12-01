

# PipelineIngestRequest


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**artifacts** | **Object** | Artifact links: Playwright HTML report, trace, video, logs, etc. |  [optional] |
|**asyncMode** | **Boolean** |  |  [optional] |
|**branch** | **String** |  |  [optional] |
|**cadence** | **String** |  |  [optional] |
|**campaign** | **String** | Campaign name (created if missing). Defaults to \&quot;CI\&quot;. |  [optional] |
|**commit** | **String** |  |  [optional] |
|**content** | **String** |  |  |
|**createdByName** | **String** | CI bot / token / actor name shown in the suites table. |  [optional] |
|**dryRun** | **Boolean** | When true, report cases that would be auto-created without persisting creates. |  [optional] |
|**environment** | **Object** |  |  [optional] |
|**externalRef** | **String** |  |  [optional] |
|**format** | **String** | &#x60;junit&#x60;, &#x60;vulyk_json&#x60;, &#x60;playwright_json&#x60;, or &#x60;pytest_json&#x60;. |  |
|**iteration** | **String** | Iteration name (created if missing). Defaults to pipeline/ref name. |  [optional] |
|**iterationReference** | **String** |  |  [optional] |
|**pipelineUrl** | **String** | Clickable pipeline URL stored on the suite run. |  [optional] |
|**provider** | **String** | CI provider hint (&#x60;github&#x60;, &#x60;gitlab&#x60;, &#x60;jenkins&#x60;, …) for readable run ids / badges. |  [optional] |
|**repo** | **String** |  |  [optional] |
|**runName** | **String** | Display name for the automated suite / run. |  [optional] |
|**source** | **String** |  |  [optional] |



