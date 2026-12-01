
# CaseExecutionHistoryItem


## Properties

Name | Type
------------ | -------------
`duration_ms` | number
`exec_number` | number
`executed_by` | string
`executed_on` | Date
`iteration_id` | string
`linked_issues` | number
`mode` | string
`path` | string
`plan_type` | string
`result_id` | string
`run_id` | string
`status` | string

## Example

```typescript
import type { CaseExecutionHistoryItem } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "duration_ms": null,
  "exec_number": null,
  "executed_by": null,
  "executed_on": null,
  "iteration_id": null,
  "linked_issues": null,
  "mode": null,
  "path": null,
  "plan_type": null,
  "result_id": null,
  "run_id": null,
  "status": null,
} satisfies CaseExecutionHistoryItem

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CaseExecutionHistoryItem
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


