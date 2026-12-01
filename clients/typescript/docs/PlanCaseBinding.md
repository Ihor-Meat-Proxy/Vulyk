
# PlanCaseBinding

Plan case entry with optional dataset override (#237).

## Properties

Name | Type
------------ | -------------
`case_id` | string
`dataset_id` | string

## Example

```typescript
import type { PlanCaseBinding } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_id": null,
  "dataset_id": null,
} satisfies PlanCaseBinding

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as PlanCaseBinding
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


