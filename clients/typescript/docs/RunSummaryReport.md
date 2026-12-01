
# RunSummaryReport


## Properties

Name | Type
------------ | -------------
`counts` | [StatusCounts](StatusCounts.md)
`finished_at` | Date
`name` | string
`pass_rate` | number
`project_id` | string
`run_id` | string
`started_at` | Date
`status` | string

## Example

```typescript
import type { RunSummaryReport } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "counts": null,
  "finished_at": null,
  "name": null,
  "pass_rate": null,
  "project_id": null,
  "run_id": null,
  "started_at": null,
  "status": null,
} satisfies RunSummaryReport

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RunSummaryReport
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


