

# CreateStep


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**action** | **String** |  |  [optional] |
|**calledCaseId** | **UUID** | Call another case in the same project (#236). Stores one placeholder row; &#x60;action&#x60; / &#x60;expected_result&#x60; / &#x60;data&#x60; are ignored. Mutually exclusive with &#x60;shared_step_id&#x60;. Expansion (max depth 5, cycle detection) runs at execute time. |  [optional] |
|**data** | **String** |  |  [optional] |
|**expectedResult** | **String** |  |  [optional] |
|**sharedStepId** | **UUID** | Reference a shared step in the same project. The step is expanded into one case step per shared step line; &#x60;action&#x60; / &#x60;expected_result&#x60; / &#x60;data&#x60; are ignored. Consecutive entries with the same id expand once (safe to echo fetched steps). |  [optional] |



