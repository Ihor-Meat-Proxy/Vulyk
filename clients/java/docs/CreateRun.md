

# CreateRun


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**caseIds** | **List&lt;UUID&gt;** |  |  [optional] |
|**caseStatuses** | **List&lt;String&gt;** |  |  [optional] |
|**configurationIds** | **List&lt;UUID&gt;** | Library configuration ids for matrix expansion (#238). Empty &#x3D; no matrix (run items keep &#x60;configuration_id&#x60; NULL). Selected configs are grouped by group; the cartesian product across groups becomes run_configurations. |  [optional] |
|**description** | **String** |  |  [optional] |
|**externalRef** | **String** |  |  [optional] |
|**includeAllCases** | **Boolean** | When true, include every project case if no other selectors are set. |  [optional] |
|**meta** | **Object** |  |  [optional] |
|**milestoneId** | **UUID** | Optional milestone / release (#241). |  [optional] |
|**name** | **String** |  |  |
|**planId** | **UUID** |  |  [optional] |
|**source** | **String** |  |  [optional] |
|**start** | **Boolean** | Start the run immediately (status&#x3D;in_progress) when creating with items. |  [optional] |
|**status** | **String** | MCP/CLI-compatible initial status (default draft; ignored when &#x60;start&#x60; is true). |  [optional] |
|**suiteIds** | **List&lt;UUID&gt;** |  |  [optional] |
|**tagNames** | **List&lt;String&gt;** |  |  [optional] |



