

# TestStep


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**action** | **String** |  |  |
|**calledCaseId** | **UUID** | Call-to-test placeholder: another case in the same project (#236). Stored as one row at save time; expanded into the callee&#39;s steps when executed. |  [optional] |
|**caseId** | **UUID** |  |  |
|**data** | **String** |  |  |
|**expectedResult** | **String** |  |  |
|**id** | **UUID** |  |  |
|**position** | **Integer** |  |  |
|**sharedStepId** | **UUID** | Set when this step was expanded from a shared step library block (#235). |  [optional] |



