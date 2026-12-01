

# CloneCase

Optional overrides when cloning a case (`POST …/cases/{case_id}/clone`).

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**clearSuite** | **Boolean** | When true, place the clone at project root (unfiled), ignoring &#x60;suite_id&#x60;. |  [optional] |
|**suiteId** | **UUID** | Place the clone in this suite. Omit to keep the source case&#39;s suite. |  [optional] |



