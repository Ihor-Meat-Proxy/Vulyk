
# TestPlanDetail


## Properties

Name | Type
------------ | -------------
`case_count` | number
`case_ids` | Array&lt;string&gt;
`cases` | [Array&lt;PlanCaseBinding&gt;](PlanCaseBinding.md)
`plan` | [TestPlan](TestPlan.md)

## Example

```typescript
import type { TestPlanDetail } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_count": null,
  "case_ids": null,
  "cases": null,
  "plan": null,
} satisfies TestPlanDetail

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as TestPlanDetail
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


