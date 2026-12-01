
# CaseResultsSummary


## Properties

Name | Type
------------ | -------------
`blocked` | number
`case_id` | string
`failed` | number
`latest_executed_at` | Date
`latest_status` | string
`pass_rate` | number
`passed` | number
`retest` | number
`skipped` | number
`total_results` | number

## Example

```typescript
import type { CaseResultsSummary } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "blocked": null,
  "case_id": null,
  "failed": null,
  "latest_executed_at": null,
  "latest_status": null,
  "pass_rate": null,
  "passed": null,
  "retest": null,
  "skipped": null,
  "total_results": null,
} satisfies CaseResultsSummary

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CaseResultsSummary
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


