

# Project


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**caseKeyPrefix** | **String** | Auto-derived uppercase initials used for case keys (e.g. KOC). |  |
|**ciUnmatchedPolicy** | **String** | Unmatched CI result policy: &#x60;off&#x60;, &#x60;create_passed&#x60;, &#x60;create_all&#x60;, &#x60;fail_unmatched&#x60;. |  [optional] |
|**createdAt** | **OffsetDateTime** |  |  |
|**description** | **String** |  |  |
|**id** | **UUID** |  |  |
|**isSample** | **Boolean** | Seeded demo project (admin can remove/re-seed). |  [optional] |
|**key** | **String** |  |  |
|**name** | **String** |  |  |
|**nextCaseNumber** | **Integer** | Monotonic counter; next allocated case uses this+1. Never decreases. |  |
|**updatedAt** | **OffsetDateTime** |  |  |



