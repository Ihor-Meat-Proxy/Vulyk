
# TestResultHistoryItem

A result row enriched for history timelines (run name, executor, counts).

## Properties

Name | Type
------------ | -------------
`attachment_count` | number
`defect_count` | number
`executed_by_email` | string
`executed_by_name` | string
`result` | [TestResult](TestResult.md)
`run_name` | string
`steps` | [Array&lt;ResultStep&gt;](ResultStep.md)

## Example

```typescript
import type { TestResultHistoryItem } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "attachment_count": null,
  "defect_count": null,
  "executed_by_email": null,
  "executed_by_name": null,
  "result": null,
  "run_name": null,
  "steps": null,
} satisfies TestResultHistoryItem

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as TestResultHistoryItem
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


