
# IterationStatusCounts


## Properties

Name | Type
------------ | -------------
`blocked` | number
`failed` | number
`passed` | number
`ready` | number
`running` | number
`skipped` | number
`total` | number
`untestable` | number

## Example

```typescript
import type { IterationStatusCounts } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "blocked": null,
  "failed": null,
  "passed": null,
  "ready": null,
  "running": null,
  "skipped": null,
  "total": null,
  "untestable": null,
} satisfies IterationStatusCounts

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as IterationStatusCounts
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


