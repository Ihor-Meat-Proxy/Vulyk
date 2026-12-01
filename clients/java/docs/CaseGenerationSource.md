

# CaseGenerationSource


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**baseRef** | **String** |  |  |
|**caseId** | **UUID** |  |  |
|**commitSha** | **String** |  |  [optional] |
|**createdAt** | **OffsetDateTime** |  |  |
|**headRef** | **String** |  |  |
|**includedPaths** | **List&lt;String&gt;** |  |  |
|**llmConfigId** | **UUID** | Optional FK to the project/global &#x60;llm_configs&#x60; row used at generation time. |  [optional] |
|**llmModel** | **String** | Model id that produced the case. |  [optional] |
|**llmProvider** | **String** | LLM vendor id (&#x60;mock&#x60;, &#x60;openai&#x60;, &#x60;openrouter&#x60;, …). |  [optional] |
|**meta** | **Object** |  |  [optional] |
|**provider** | **String** | Git host for the diff path (&#x60;github&#x60; / &#x60;gitlab&#x60; / …). Not the LLM vendor. |  |
|**pullNumber** | **Integer** |  |  [optional] |
|**pullUrl** | **String** |  |  [optional] |
|**repoId** | **UUID** |  |  [optional] |
|**source** | **String** |  |  |



