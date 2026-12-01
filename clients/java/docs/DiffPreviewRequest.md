

# DiffPreviewRequest


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**baseRef** | **String** | Compare base (e.g. &#x60;main&#x60;). Ignored when &#x60;pull_number&#x60; is set (uses PR target). |  [optional] |
|**excludePaths** | **List&lt;String&gt;** |  |  [optional] |
|**headRef** | **String** | Compare head (branch or SHA). Ignored when &#x60;pull_number&#x60; is set (uses PR head). |  [optional] |
|**includePaths** | **List&lt;String&gt;** |  |  [optional] |
|**pullNumber** | **Long** | Open PR/MR number (GitHub/Gitea/Forgejo) or MR iid (GitLab). |  [optional] |
|**repoId** | **UUID** |  |  |
|**tokenBudget** | **Long** | Soft token budget for the preview selection (default 8000). |  [optional] |



