
# CreatePlan


## Properties

Name | Type
------------ | -------------
`case_ids` | Array&lt;string&gt;
`cases` | [Array&lt;PlanCaseBinding&gt;](PlanCaseBinding.md)
`description` | string
`milestone_id` | string
`name` | string

## Example

```typescript
import type { CreatePlan } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_ids": null,
  "cases": null,
  "description": null,
  "milestone_id": null,
  "name": null,
} satisfies CreatePlan

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreatePlan
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


