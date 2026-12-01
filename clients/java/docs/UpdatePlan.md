

# UpdatePlan


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**caseIds** | **List&lt;UUID&gt;** |  |  [optional] |
|**cases** | [**List&lt;PlanCaseBinding&gt;**](PlanCaseBinding.md) | When set, replaces plan cases (including dataset overrides). Preferred over &#x60;case_ids&#x60;. |  [optional] |
|**description** | **String** |  |  [optional] |
|**milestoneId** | **UUID** | Set to link; &#x60;null&#x60; clears. Omit to leave unchanged (#241). |  [optional] |
|**name** | **String** |  |  [optional] |



