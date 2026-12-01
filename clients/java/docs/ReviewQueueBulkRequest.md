

# ReviewQueueBulkRequest


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**action** | **String** | &#x60;accept&#x60; sets status &#x60;ready&#x60; (after optional per-item patches). &#x60;reject&#x60; **deletes** the draft case (clear “discard from queue” semantics; use normal case APIs to deprecate already-accepted cases). |  |
|**items** | [**List&lt;ReviewQueueBulkItem&gt;**](ReviewQueueBulkItem.md) |  |  |



